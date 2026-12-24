//! LES ÉCHECS PAR CAUSE (`useWebPlaybackProblem`, `WatchDesktop.tsx`) : la fiche, la négociation
//! et le lecteur réunis — chaque échec devient UN message du modèle commun, diagnostiqué par la
//! chaîne du moteur (`playback::problems` : sondes des serveurs, du flux, du fichier source), et
//! ses gestes passent ici : réessayer là où la lecture s'est arrêtée, qualité réduite, autre
//! version, sans sous-titres, retour à la fiche. Un échec passe d'abord par le portillon de la panne
//! de Jellyfin (`outage.rs`) : tu pendant la panne, diagnostiqué quand il le dit (`Diagnose`).
//! Le fichier GARDÉ qui a disparu a son écran à lui (`MediaMissingScreen`), sans diagnostic.
//! Écart assumé avec CEF : pas de lecteur web de secours — un défaut du LECTEUR (`isPlayerFault`)
//! se dit comme les autres.

mod actions;
mod probes;
mod report;

use gpui::Context;
use tentacle_core::playback::problems::{
    DescribeProblemInput, DiagnosedFailure, PlaybackDiagnosisEnv, PlaybackFailureScene, ProblemAvailability,
    ProblemModel, cause_in, describe_problem, finish_playback_diagnosis, plan_playback_diagnosis, wire_name,
};
use tentacle_core::playback::recovery::{
    DiagnosisQualityPreset, PlaybackFailure, PlaybackVersionSource, lower_quality_tier, next_version_id,
};

use super::PlayerStage;
use crate::contract::{PlayerErrorCode, PlayerPhase};
use crate::session::native_tracks::image_subtitle;

/// « Tentacle desktop 1.50.0 » — pour les détails transmis à l'administrateur.
const APP: &str = concat!("Tentacle desktop ", env!("TENTACLE_DESKTOP_VERSION"));

#[derive(Default)]
pub(super) struct ProblemState {
    /// Le dernier échec signalé, retenu pour le portillon (tu pendant une panne de Jellyfin).
    pending: Option<PlaybackFailure>,
    /// Les sondes tournent : l'attente reste à l'écran.
    pub(super) diagnosing: bool,
    diagnosed: Option<DiagnosedFailure>,
    /// Chaque diagnostic porte un numéro : celui d'une lecture dépassée s'écarte.
    seq: u64,
    /// La première image est passée (`startedRef`) : « Réessayer » reprend à l'arrêt.
    started: bool,
    /// Le fichier gardé n'est plus sur le disque : son écran à lui.
    pub(super) media_missing: bool,
    /// Les détails techniques sont dépliés ; « Copié » depuis cet instant.
    pub(super) details_open: bool,
    pub(super) copied: Option<std::time::Instant>,
    /// Ce que la séance et le lecteur disaient au pas d'avant : un échec se signale UNE fois.
    opening_failed: bool,
    player_failed: bool,
}

impl PlayerStage {
    /// Une lecture neuve (un autre titre, « Réessayer ») : une page sans le message d'avant.
    pub(super) fn reset_problem(&mut self) {
        let seq = self.problem.seq + 1;
        self.problem = ProblemState {
            seq,
            ..ProblemState::default()
        };
    }

    /// Le message s'efface (un geste, le flux rouvert au retour de Jellyfin) : la lecture repart,
    /// l'attente revient ; un diagnostic en cours s'écarte.
    pub(super) fn clear_problem(&mut self) {
        self.problem.seq += 1;
        self.problem.diagnosing = false;
        self.problem.diagnosed = None;
        self.problem.pending = None;
    }

    /// Après chaque pas de la séance et du lecteur : un échec NOUVEAU est signalé.
    pub(super) fn watch_failures(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let state = playing.player.read(cx).state();
        self.problem.started |= state.started;
        let watch_refusal = match &session.watch {
            Some(Err(code)) => Some(code.as_str()),
            _ => None,
        };
        let opening = report::opening_failure(&playing.target.item_id, watch_refusal, &session.opening);
        let failed = (state.phase == PlayerPhase::Failed).then_some(state.error).flatten();
        let opening_failed = opening.is_some();
        let player_failed = failed.is_some();
        let mut reports = Vec::new();
        let mut fresh = None;
        if opening_failed && !self.problem.opening_failed {
            reports.extend(opening);
        }
        if let Some(error) = failed.filter(|_| !self.problem.player_failed) {
            if error.code == PlayerErrorCode::MediaMissing {
                self.problem.media_missing = true;
                self.leave_pip_for_problem(cx);
                cx.notify();
            }
            fresh = Some(error);
        }
        self.problem.opening_failed = opening_failed;
        self.problem.player_failed = player_failed;
        // Une simple coupure se rouvre d'elle-même ; tout le reste est un échec.
        if let Some(error) = fresh.filter(|error| !self.reopen_if_cut(*error, cx)) {
            reports.extend(report::player_failure(error));
        }
        for failure in reports {
            self.problem.pending = Some(failure);
            self.report_to_gate(cx);
        }
    }

    /// Le portillon dit de diagnostiquer : l'échec retenu passe aux sondes, puis devient un message.
    pub(super) fn diagnose_pending(&mut self, cx: &mut Context<Self>) {
        let Some(failure) = self.problem.pending.take() else {
            return;
        };
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok()).cloned();
        let stream = session.stream.clone();
        let transcoding = stream.as_ref().is_some_and(|stream| !stream.is_direct_play);
        let burning = transcoding
            && watch
                .as_ref()
                .is_some_and(|watch| image_subtitle(watch, session.subtitle).is_some());
        let scene = PlaybackFailureScene {
            started: self.problem.started,
            transcoding,
            burning_subtitles: burning,
            local: session.local.is_some(),
            has_stream_url: stream.is_some(),
            has_source_url: watch.as_ref().is_some_and(|watch| watch.media_source_id.is_some()),
        };
        let offline = tentacle_gpui_kit::connectivity::view(cx)
            .is_some_and(|view| view.reason == Some(tentacle_client::OfflineReason::Network));
        let env = PlaybackDiagnosisEnv {
            // Le droit de convertir du compte n'est pas lu ici (CEF : `tentacle_user`) : seul le
            // refus du serveur le dit.
            transcode_allowed: None,
            device_offline: offline.then_some(true),
            app: Some(APP.to_owned()),
        };
        let plan = plan_playback_diagnosis(&failure, &scene, &env);
        let client = session.client();
        let stream_url = stream.as_ref().map(|stream| stream.stream_url.clone());
        let source = watch.as_ref().and_then(|watch| {
            watch
                .media_source_id
                .clone()
                .map(|source| (watch.item_id.clone(), source))
        });
        self.problem.seq += 1;
        let seq = self.problem.seq;
        self.problem.diagnosing = true;
        cx.notify();
        cx.spawn(async move |stage, cx| {
            let source_url = match source.filter(|_| plan.probe_source) {
                Some((item, source)) => probes::source_url(&client, &item, &source).await,
                None => None,
            };
            let stream = stream_url.filter(|_| plan.probe_stream).map(probes::start);
            let source = source_url.map(probes::start);
            let reachability = if plan.probe_servers {
                probes::probe_servers(&client).await
            } else {
                None
            };
            let (stream, source) = (probes::finish(stream).await, probes::finish(source).await);
            let diagnosed =
                finish_playback_diagnosis(&plan, &scene, &env, reachability, stream.as_ref(), source.as_ref());
            let _ = stage.update(cx, |stage, cx| {
                if stage.problem.seq != seq {
                    return;
                }
                crate::video::mpv::trace::line(
                    "problem",
                    || serde_json::json!({ "cause": diagnosed.cause, "context": diagnosed.context }),
                );
                // Au journal de l'app (`logs/tentacle-gpui.log`) : la cause et le contexte, jamais une adresse.
                log::warn!(
                    "lecture en échec : cause {:?}, contexte {:?}",
                    diagnosed.cause,
                    diagnosed.context
                );
                stage.problem.diagnosing = false;
                stage.problem.diagnosed = Some(diagnosed);
                stage.leave_pip_for_problem(cx);
                // L'échec est dit : la salle de Watch Together ne l'attend plus (`notifyFatalError`).
                stage.wt_fatal(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Le message, composé avec ce qui est possible À CET INSTANT (`describeProblem`).
    pub(super) fn problem_model(&self, cx: &Context<Self>) -> Option<ProblemModel> {
        let diagnosed = self.problem.diagnosed.as_ref()?;
        let playing = self.playing.as_ref()?;
        let session = playing.session.read(cx);
        let availability = ProblemAvailability {
            can_lower_quality: Some(self.lower_tier(cx).is_some()),
            has_other_version: Some(self.other_version(cx).is_some()),
            subtitles_active: Some(session.subtitle.is_some()),
            ..ProblemAvailability::default()
        };
        Some(describe_problem(&DescribeProblemInput {
            cause: cause_in(diagnosed.cause, tentacle_gpui_kit::session::direct(cx)),
            context: diagnosed.context,
            availability: Some(availability),
            details: Some(diagnosed.details.clone()),
            values: None,
            presentation: None,
        }))
    }

    /// Un palier plus léger existe-t-il pour ce flux ?
    pub(in crate::stage) fn can_lower(&self, cx: &Context<Self>) -> bool {
        self.lower_tier(cx).is_some()
    }

    /// Le palier sous celui servi (`lowerQualityTier`) : de « Originale » à la conversion, puis palier
    /// par palier ; un palier courant inconnu : le premier qui impose un débit.
    fn lower_tier(&self, cx: &Context<Self>) -> Option<tentacle_client::QualityPreset> {
        let session = self.playing.as_ref()?.session.read(cx);
        let presets: Vec<DiagnosisQualityPreset> = session
            .ladder
            .iter()
            .map(|preset| DiagnosisQualityPreset {
                key: wire_name(&preset.key),
                bitrate: preset.bitrate,
            })
            .collect();
        let shown = session.shown_bitrate();
        let current = session
            .ladder
            .iter()
            .find(|preset| preset.bitrate == shown)
            .map(|preset| wire_name(&preset.key))
            .unwrap_or_default();
        let lower = lower_quality_tier(&presets, &current)?;
        session
            .ladder
            .iter()
            .find(|preset| wire_name(&preset.key) == lower)
            .cloned()
    }

    /// La version suivante du titre (`nextVersionId`), s'il en a plusieurs.
    fn other_version(&self, cx: &Context<Self>) -> Option<String> {
        let session = self.playing.as_ref()?.session.read(cx);
        let watch = session.watch.as_ref()?.as_ref().ok()?;
        let sources: Vec<PlaybackVersionSource> =
            serde_json::from_value(watch.item.get("MediaSources")?.clone()).ok()?;
        let current = session.version.clone().or_else(|| watch.media_source_id.clone());
        next_version_id(Some(sources.as_slice()), current.as_deref())
    }
}

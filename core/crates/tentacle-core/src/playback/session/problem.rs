//! LES ÉCHECS PAR CAUSE : la fiche, la négociation et le lecteur réunis — chaque échec devient UN message du modèle
//! commun, diagnostiqué par la chaîne du moteur (sondes des serveurs, du flux, du fichier source), et ses gestes
//! passent ici : réessayer là où la lecture s'est arrêtée, qualité réduite, autre version, sans sous-titres. Un échec
//! passe d'abord par le portillon de la panne : tu pendant la panne, diagnostiqué quand il le dit.

use super::fault::{opening_failure, player_failure};
use super::load::image_subtitle;
use super::probe::{probe_servers, probe_stream, source_url};
use super::report::PlayerFault;
use super::seat::Seat;
use super::state::Session;
use super::view::{PlayerExit, PlayerSessionNews};
use crate::connectivity;
use crate::context::CoreContext;
use crate::host::sync::both;
use crate::offline::rules::connectivity::OfflineReason;
use crate::playback::problems::{
    DescribeProblemInput, DiagnosedFailure, PlaybackDiagnosisEnv, PlaybackFailureScene, ProblemActionKey,
    ProblemAvailability, ProblemModel, StreamProbe, cause_in, describe_problem, finish_playback_diagnosis,
    plan_playback_diagnosis,
};
use crate::playback::recovery::{PlaybackFailure, PlaybackFailureMarker, PlaybackVersionSource, next_version_id};

#[derive(Default)]
pub(super) struct Trouble {
    /// Le dernier échec signalé, retenu pour le portillon.
    pending: Option<PlaybackFailure>,
    /// Les sondes tournent.
    pub diagnosing: bool,
    diagnosed: Option<DiagnosedFailure>,
    /// Chaque diagnostic porte un numéro : celui d'une lecture dépassée s'écarte.
    seq: u64,
    /// La première image est passée une fois : « Réessayer » reprend à l'arrêt.
    pub started: bool,
    /// Un saut n'a rien ramené : « Réessayer » reprend au passage visé.
    pub resume_at: Option<f64>,
    pub missing_file: bool,
    /// Ce que l'ouverture et le lecteur disaient au fait d'avant : un échec se signale UNE fois.
    opening_failed: bool,
    player_failed: bool,
}

impl Trouble {
    /// Un flux neuf part : le prochain échec du lecteur en sera un nouveau.
    pub fn reopened(&mut self) {
        self.player_failed = false;
        self.resume_at = None;
    }
}

impl Session {
    /// Le message, composé avec ce qui est possible À CET INSTANT.
    pub fn problem_model(&self, direct: bool) -> Option<ProblemModel> {
        let diagnosed = self.trouble.diagnosed.as_ref()?;
        let availability = ProblemAvailability {
            can_lower_quality: Some(self.lighter().is_some()),
            has_other_version: Some(self.other_version().is_some()),
            subtitles_active: Some(self.subtitle.is_some()),
            // Un fichier gardé qui ne se lit pas : le téléphone propose le serveur à la place.
            can_play_online: Some(self.kept.is_some() && self.on_a_phone()),
            ..ProblemAvailability::default()
        };
        Some(describe_problem(&DescribeProblemInput {
            cause: cause_in(diagnosed.cause, direct),
            context: diagnosed.context,
            availability: Some(availability),
            details: Some(diagnosed.details.clone()),
            values: None,
            presentation: None,
        }))
    }

    /// La version suivante du titre, s'il en a plusieurs.
    fn other_version(&self) -> Option<String> {
        let watch = self.watch()?;
        let sources: Vec<PlaybackVersionSource> =
            serde_json::from_value(watch.item.get("MediaSources")?.clone()).ok()?;
        let current = self.version.clone().or_else(|| watch.media_source_id.clone());
        next_version_id(Some(sources.as_slice()), current.as_deref())
    }

    /// Ce qu'on sait de la lecture au moment de l'échec.
    fn scene(&self) -> PlaybackFailureScene {
        let transcoding = self.stream.as_ref().is_some_and(|stream| !stream.is_direct_play);
        let image = self
            .watch()
            .is_some_and(|watch| image_subtitle(watch, self.subtitle).is_some());
        PlaybackFailureScene {
            started: self.trouble.started,
            transcoding,
            burning_subtitles: transcoding && image,
            local: self.kept.is_some(),
            has_stream_url: self.stream.is_some(),
            has_source_url: self.watch().is_some_and(|watch| watch.media_source_id.is_some()),
        }
    }

    /// Où reprendre après un échec : à l'arrêt si la lecture avait démarré, sinon d'où part ce titre.
    fn restart_at(&self) -> f64 {
        if let Some(aimed) = self.trouble.resume_at {
            aimed
        } else if self.trouble.started {
            self.resting_place()
        } else {
            self.first_seconds().unwrap_or(0.0)
        }
    }
}

/// La sonde d'une adresse, s'il y en a une.
async fn probe(context: &CoreContext, url: Option<String>) -> Option<StreamProbe> {
    match url {
        Some(url) => Some(probe_stream(context, url).await),
        None => None,
    }
}

impl Seat {
    /// Le message s'efface (un geste, le flux rouvert au retour de Jellyfin) : un diagnostic en cours s'écarte.
    pub(super) fn clear_problem(&self) {
        self.with(|session| {
            session.trouble.seq += 1;
            session.trouble.diagnosing = false;
            session.trouble.diagnosed = None;
            session.trouble.pending = None;
        });
    }

    /// Un échec que personne n'a dit : une attente trop longue.
    pub(super) fn fail(&self, marker: PlaybackFailureMarker) {
        self.with(|session| {
            session.trouble.pending = Some(PlaybackFailure::Marker {
                marker,
                jellyfin_error_code: None,
            });
        });
        self.report_to_gate();
        self.tell();
    }

    /// Un échec NOUVEAU de l'ouverture ou du lecteur est signalé.
    pub(super) fn watch_failures(&self) {
        let seen = self.with(|session| {
            session.trouble.started |= session.facts.started;
            let opening = opening_failure(session);
            let fault = session.facts.fault.clone().filter(|_| session.failed());
            let opening_new = !std::mem::replace(&mut session.trouble.opening_failed, opening.is_some());
            let player_new = !std::mem::replace(&mut session.trouble.player_failed, fault.is_some());
            let fault = fault.filter(|_| player_new);
            session.trouble.missing_file |= fault == Some(PlayerFault::MissingFile);
            (opening.filter(|_| opening_new), fault)
        });
        let Some((opening, fault)) = seen else { return };
        let mut failures: Vec<PlaybackFailure> = opening.into_iter().collect();
        // Une simple coupure se rouvre d'elle-même, un autre lecteur peut réussir là où celui-ci échoue ; le reste est
        // un échec.
        if let Some(fault) = fault.filter(|fault| !self.reopen_if_cut(fault) && !self.fall_back(fault)) {
            failures.extend(player_failure(&fault));
        }
        for failure in failures {
            self.with(|session| session.trouble.pending = Some(failure));
            self.report_to_gate();
        }
    }

    /// Le portillon dit de diagnostiquer : l'échec retenu passe aux sondes, puis devient un message.
    pub(super) fn diagnose_pending(&self) {
        let offline = connectivity::current(&self.context).reason == Some(OfflineReason::Network);
        let begun = self.with(|session| {
            let failure = session.trouble.pending.take()?;
            let scene = session.scene();
            let env = PlaybackDiagnosisEnv {
                // Le droit de convertir du compte, quand il est connu ; sinon seul le refus du serveur le dit.
                transcode_allowed: session.engine.rights.map(|rights| rights.video_transcoding),
                device_offline: offline.then_some(true),
                app: Some(session.setup.app.clone()),
            };
            let plan = plan_playback_diagnosis(&failure, &scene, &env);
            let stream = session.stream.as_ref().map(|stream| stream.stream_url.clone());
            let source = session
                .watch()
                .and_then(|watch| Some((watch.item_id.clone(), watch.media_source_id.clone()?)));
            session.trouble.seq += 1;
            session.trouble.diagnosing = true;
            Some((session.trouble.seq, scene, env, plan, stream, source))
        });
        let Some((seq, scene, env, plan, stream, source)) = begun.flatten() else {
            return;
        };
        self.tell();
        let seat = self.clone();
        self.spawn(async move {
            let context = &seat.context;
            let source = source.filter(|_| plan.probe_source);
            let source = source.and_then(|(item, version)| source_url(context, &item, &version));
            let stream = stream.filter(|_| plan.probe_stream);
            // Les octets du flux et du fichier source, pendant qu'on sonde les serveurs.
            let bytes = both(probe(context, stream), probe(context, source));
            let servers = async {
                if plan.probe_servers {
                    probe_servers(context).await
                } else {
                    None
                }
            };
            let (reachability, (stream, source)) = both(servers, bytes).await;
            let diagnosed =
                finish_playback_diagnosis(&plan, &scene, &env, reachability, stream.as_ref(), source.as_ref());
            let told = seat.with(|session| {
                if session.trouble.seq != seq {
                    return false;
                }
                // Au journal de l'app : la cause et le contexte, jamais une adresse.
                log::warn!(
                    "lecture en échec : cause {:?}, contexte {:?}",
                    diagnosed.cause,
                    diagnosed.context
                );
                session.trouble.diagnosing = false;
                session.trouble.diagnosed = Some(diagnosed);
                true
            });
            if told == Some(true) {
                seat.tell();
            }
        });
    }

    /// Un geste d'un échec, ou d'une attente trop longue.
    pub(super) fn act_on_problem(&self, key: ProblemActionKey) {
        use ProblemActionKey as K;
        let state = self.with(|session| {
            let unread = !matches!(session.item, Some(Ok(_))) || session.trouble.missing_file;
            (session.restart_at(), unread)
        });
        let Some((at, unread)) = state else { return };
        let ready = match key {
            // Rien à rouvrir : le titre se relit, puis sa lecture recommence.
            K::Retry if unread => return self.start_over(),
            K::Retry => Some(true),
            K::LowerQuality => self.with(|session| {
                let lighter = session.lighter();
                if let Some(preset) = &lighter {
                    session.pick_quality(preset);
                }
                lighter.is_some()
            }),
            K::WithoutSubtitles => {
                self.drop_subtitle();
                Some(true)
            }
            K::OtherVersion => self.with(|session| {
                let version = session.other_version();
                let found = version.is_some();
                session.version = version.or(session.version.take());
                found
            }),
            // Revenir, se connecter : à l'app. Le bureau le sait de lui-même, un téléphone l'apprend.
            _ => {
                if self.with(|session| session.on_a_phone()) == Some(true) {
                    let to = PlayerExit::App { key };
                    self.say(PlayerSessionNews::Leave { to });
                }
                None
            }
        };
        if ready == Some(true) {
            self.clear_problem();
            self.reopen(at);
        }
    }

    /// Le titre rouvert de zéro : relu, puis lu. Déjà commencé, il revient où l'on en était, pas à l'instant demandé.
    fn start_over(&self) {
        let target = self.with(|session| {
            let mut target = session.target.clone();
            if session.trouble.started {
                target.start_seconds = None;
            }
            session.outage.stop();
            let mut fresh = Session::new(target.clone(), session.setup.clone(), session.neighbours.clone());
            // Les numéros continuent : un écho d'avant s'écarte.
            fresh.loads = session.loads;
            fresh.negotiation = session.negotiation + 1;
            fresh.presence = std::mem::take(&mut session.presence);
            fresh.screen = std::mem::take(&mut session.screen);
            fresh.said = std::mem::take(&mut session.said);
            *session = fresh;
            target
        });
        let Some(target) = target else { return };
        self.arm_outage();
        self.tell();
        let seat = self.clone();
        self.spawn(async move {
            seat.look_again().await;
            seat.run(target).await;
        });
    }
}

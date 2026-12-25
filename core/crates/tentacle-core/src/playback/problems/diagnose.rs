//! Le DIAGNOSTIC d'un échec de lecture, sa part pure (`diagnosePlaybackFailure` de
//! `problems/playbackDiagnosis.ts`, shared), en deux temps autour des sondes que la plateforme
//! mène : le PLAN (l'échec mis en faits, avec le contexte de la lecture, et les sondes à lancer),
//! puis la FIN (les réponses des sondes ajoutées, la cause, le contexte, les détails). Il n'en sort
//! qu'une cause, un contexte et des détails ; le message se compose au rendu (`describe_problem`),
//! avec ce qui est possible À CET INSTANT.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::classify::classify_problem;
use super::details::problem_details;
use super::probes::{should_probe_source, should_probe_stream, with_probes};
use super::raw::{ProblemFacts, RawProblem, Reachability, StreamForm, StreamProbe};
use super::types::{ProblemCause, ProblemContext, ProblemDetail};
use crate::playback::recovery::{PlaybackFailure, collect_playback_failure};

/// Ce que le lecteur sait de sa lecture au moment de l'échec (`PlaybackFailureContext`, sans les
/// adresses : la plateforme les garde pour ses sondes).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlaybackFailureScene {
    /// La première image est passée : « La lecture s'est arrêtée ».
    pub started: bool,
    pub transcoding: bool,
    pub burning_subtitles: bool,
    /// Un fichier gardé sur l'appareil : rien à sonder sur le réseau.
    pub local: bool,
    /// Le lecteur avait une adresse de flux.
    pub has_stream_url: bool,
    /// L'adresse du fichier source (flux statique) est connue.
    pub has_source_url: bool,
}

/// Ce que l'appareil apporte (`PlaybackDiagnosisEnv`, sans sa sonde).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlaybackDiagnosisEnv {
    pub transcode_allowed: Option<bool>,
    pub device_offline: Option<bool>,
    /// « Tentacle desktop 1.50.0 » — pour les détails transmis à l'administrateur.
    pub app: Option<String>,
}

/// Le plan : l'échec brut complet, ses faits, et les sondes à lancer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackDiagnosisPlan {
    pub raw: RawProblem,
    pub facts: ProblemFacts,
    /// Qui ne répond pas (le serveur Tentacle, Jellyfin derrière, le réseau de l'appareil).
    pub probe_servers: bool,
    /// Un octet du flux (en suivant ses listes HLS).
    pub probe_stream: bool,
    /// Un octet du fichier source.
    pub probe_source: bool,
}

/// `DiagnosedFailure`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosedFailure {
    pub cause: ProblemCause,
    pub context: ProblemContext,
    pub details: Vec<ProblemDetail>,
}

/// Le premier temps : le contexte de la lecture ajouté à l'échec, et les sondes à lancer.
pub fn plan_playback_diagnosis(
    report: &PlaybackFailure,
    scene: &PlaybackFailureScene,
    env: &PlaybackDiagnosisEnv,
) -> PlaybackDiagnosisPlan {
    let collected = collect_playback_failure(report);
    let raw = RawProblem {
        started: Some(scene.started),
        transcoding: Some(scene.transcoding),
        burning_subtitles: Some(scene.burning_subtitles),
        local: Some(scene.local),
        transcode_allowed: env.transcode_allowed,
        device_offline: env.device_offline,
        ..RawProblem::from(collected.raw)
    };
    // Une requête en échec (la fiche, la négociation) dit déjà sa cause par son statut : la fiche
    // introuvable n'est pas un fichier manquant.
    let from_request = matches!(report, PlaybackFailure::Request { .. });
    PlaybackDiagnosisPlan {
        probe_servers: !scene.local,
        probe_stream: !scene.local && scene.has_stream_url && should_probe_stream(&raw),
        probe_source: !from_request && scene.has_source_url && should_probe_source(&raw),
        facts: ProblemFacts::from(collected.facts),
        raw,
    }
}

/// Le second temps : les réponses des sondes (absentes : pas lancées, ou sans réponse), la cause.
pub fn finish_playback_diagnosis(
    plan: &PlaybackDiagnosisPlan,
    scene: &PlaybackFailureScene,
    env: &PlaybackDiagnosisEnv,
    reachability: Option<Reachability>,
    stream: Option<&StreamProbe>,
    source: Option<&StreamProbe>,
) -> DiagnosedFailure {
    let probed = with_probes(&plan.raw, reachability, stream, source);
    let form = if scene.local {
        Some(StreamForm::Local)
    } else if !scene.has_stream_url {
        None
    } else if scene.transcoding {
        Some(StreamForm::Transcode)
    } else {
        Some(StreamForm::Direct)
    };
    let facts = ProblemFacts {
        status: probed.status.or(plan.facts.status),
        source_status: source.and_then(|source| source.status),
        stream: form,
        app: env.app.clone(),
        ..plan.facts.clone()
    };
    let context = if scene.local {
        ProblemContext::OfflinePlayback
    } else if scene.started {
        ProblemContext::PlaybackStopped
    } else {
        ProblemContext::PlaybackStart
    };
    DiagnosedFailure {
        cause: classify_problem(&probed),
        context,
        details: problem_details(&facts),
    }
}

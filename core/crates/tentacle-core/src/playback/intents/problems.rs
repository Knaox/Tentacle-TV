//! Sur la porte : le DIAGNOSTIC d'un échec de lecture et son message (`playback::problems`).
//!
//! Le client mène les sondes, le cœur décide : `planPlaybackDiagnosis` dit lesquelles lancer, le
//! client les fait (un octet du flux, en suivant ses listes HLS par `streamProbeNext`), puis
//! `finishPlaybackDiagnosis` rend la cause ; `describeProblem` en fait le message, avec ce qui est
//! possible à CET instant. Les textes sont des clés de l'espace `errors`, que le client traduit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::playback::problems::{
    self, DescribeProblemInput, DiagnosedFailure, ExtensionTrouble, PlaybackDiagnosisEnv, PlaybackDiagnosisPlan,
    PlaybackFailureScene, ProblemAvailability, ProblemEntry, ProblemLine, ProblemModel, ProblemNote, Reachability,
    StreamProbe,
};
use crate::playback::recovery::{
    self, DiagnosisQualityPreset, MpvStreamLostInput, PlaybackFailure, PlaybackVersionSource,
};

use crate::session::SessionMode;

/// Le second temps d'un diagnostic : le plan rendu, et ce que les sondes ont rapporté.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackDiagnosisFinish {
    pub plan: PlaybackDiagnosisPlan,
    pub scene: PlaybackFailureScene,
    #[serde(default)]
    pub env: PlaybackDiagnosisEnv,
    /// Absente : sonde pas lancée, ou sans réponse.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub reachability: Option<Reachability>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub stream: Option<StreamProbe>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub source: Option<StreamProbe>,
}

/// Les bornes d'une sonde du flux.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StreamProbeLimits {
    pub timeout_ms: u64,
    /// Les listes HLS suivies au plus avant de conclure que le flux répond.
    pub depth: usize,
}

/// La suite d'une sonde qui a répondu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StreamProbeNext {
    /// La réponse est une liste HLS : son corps est à lire, puis à redonner ici.
    pub playlist: bool,
    /// L'adresse à sonder ensuite ; `null` : rien à suivre, le flux répond.
    pub next: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackProblemsIntent {
    /// La cause et le contexte, mis en message : titre, raison, aide, trois gestes au plus.
    DescribeProblem {
        input: Box<DescribeProblemInput>,
    },
    /// Le message d'une PAGE qui n'a pas pu s'afficher, d'après le code de refus de la porte.
    PageProblem {
        code: String,
        #[serde(default)]
        availability: ProblemAvailability,
    },
    /// Une page d'extension qui ne s'affiche pas.
    ExtensionProblem {
        trouble: ExtensionTrouble,
        #[serde(default)]
        can_go_back: bool,
    },
    /// Les lignes de « Détails » et celles de « Copier » (une par ligne du presse-papiers), à traduire.
    ProblemLines {
        model: Box<ProblemModel>,
    },
    /// Un échec vient de se montrer : il entre au journal de l'appareil, avec la lecture en cours.
    ProblemNoted {
        note: Box<ProblemNote>,
    },
    /// Les derniers échecs montrés, le plus récent d'abord.
    ProblemJournal,
    /// Un échec arrive : ses faits, et les sondes à lancer.
    PlanPlaybackDiagnosis {
        report: Box<PlaybackFailure>,
        scene: PlaybackFailureScene,
        #[serde(default)]
        env: PlaybackDiagnosisEnv,
    },
    /// Les sondes ont répondu : la cause, le contexte, les détails.
    FinishPlaybackDiagnosis {
        input: Box<PlaybackDiagnosisFinish>,
    },
    StreamProbeLimits,
    /// Une sonde a répondu 2xx : que faire ensuite ? Sans `body`, dit seulement si la réponse est une liste.
    StreamProbeNext {
        url: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        content_type: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        body: Option<String>,
    },
    /// « Qualité réduite » : le palier suivant qui impose un débit ; `null` : aucun.
    LowerQualityTier {
        presets: Vec<DiagnosisQualityPreset>,
        current_key: String,
    },
    /// « Autre version » : la version suivante du titre ; `null` : il n'y en a qu'une.
    NextVersion {
        #[serde(default)]
        sources: Vec<PlaybackVersionSource>,
        #[serde(default)]
        #[ts(optional = nullable)]
        current_id: Option<String>,
    },
    /// mpv a-t-il perdu son flux pendant la panne de Jellyfin ?
    MpvStreamLost {
        input: MpvStreamLostInput,
    },
}

/// Les lignes d'un message, à traduire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProblemLines {
    pub details: Vec<ProblemLine>,
    pub copy: Vec<ProblemLine>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackProblemsAnswer {
    DescribeProblem(Box<ProblemModel>),
    PageProblem(Box<ProblemModel>),
    ExtensionProblem(Box<ProblemModel>),
    ProblemLines(ProblemLines),
    ProblemNoted(()),
    ProblemJournal(Vec<ProblemEntry>),
    PlanPlaybackDiagnosis(Box<PlaybackDiagnosisPlan>),
    FinishPlaybackDiagnosis(DiagnosedFailure),
    StreamProbeLimits(StreamProbeLimits),
    StreamProbeNext(StreamProbeNext),
    LowerQualityTier(Option<String>),
    NextVersion(Option<String>),
    MpvStreamLost(bool),
}

/// `direct` : la session parle à Jellyfin sans serveur Tentacle, ce qui ne répond pas est donc Jellyfin.
pub async fn handle(context: &CoreContext, intent: PlaybackProblemsIntent) -> PlaybackProblemsAnswer {
    use PlaybackProblemsAnswer as A;
    use PlaybackProblemsIntent as I;
    let direct = context.session.mode() == Some(SessionMode::Direct);
    match intent {
        I::ProblemNoted { note } => {
            problems::note_problem(context, *note).await;
            A::ProblemNoted(())
        }
        I::ProblemJournal => A::ProblemJournal(problems::journal_entries(context).await),
        I::DescribeProblem { mut input } => {
            input.cause = problems::cause_in(input.cause, direct);
            A::DescribeProblem(Box::new(problems::describe_problem(&input)))
        }
        I::PageProblem { code, availability } => {
            A::PageProblem(Box::new(problems::page_problem_of_refusal(&code, availability, direct)))
        }
        I::ExtensionProblem { trouble, can_go_back } => {
            A::ExtensionProblem(Box::new(problems::extension_problem(trouble, can_go_back)))
        }
        I::ProblemLines { model } => A::ProblemLines(ProblemLines {
            details: model.details.iter().map(problems::detail_line).collect(),
            copy: problems::problem_copy_lines(&model),
        }),
        I::PlanPlaybackDiagnosis { report, scene, env } => {
            A::PlanPlaybackDiagnosis(Box::new(problems::plan_playback_diagnosis(&report, &scene, &env)))
        }
        I::FinishPlaybackDiagnosis { input } => A::FinishPlaybackDiagnosis(problems::finish_playback_diagnosis(
            &input.plan,
            &input.scene,
            &input.env,
            input.reachability,
            input.stream.as_ref(),
            input.source.as_ref(),
        )),
        I::StreamProbeLimits => A::StreamProbeLimits(StreamProbeLimits {
            timeout_ms: problems::STREAM_PROBE_TIMEOUT_MS,
            depth: problems::STREAM_PROBE_DEPTH,
        }),
        I::StreamProbeNext {
            url,
            content_type,
            body,
        } => {
            let playlist = problems::is_playlist(&url, content_type.as_deref());
            let next = body
                .filter(|_| playlist)
                .and_then(|body| problems::first_playlist_entry(&body, &url));
            A::StreamProbeNext(StreamProbeNext { playlist, next })
        }
        I::LowerQualityTier { presets, current_key } => {
            A::LowerQualityTier(recovery::lower_quality_tier(&presets, &current_key).map(str::to_owned))
        }
        I::NextVersion { sources, current_id } => {
            A::NextVersion(recovery::next_version_id(Some(&sources), current_id.as_deref()))
        }
        I::MpvStreamLost { input } => A::MpvStreamLost(recovery::mpv_stream_lost(&input)),
    }
}

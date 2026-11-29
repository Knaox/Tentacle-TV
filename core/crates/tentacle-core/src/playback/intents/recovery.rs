//! Sur la porte : la reprise après incident — panne de Jellyfin, flux perdu,
//! ouverture lente, erreurs du lecteur — et le minuteur de « Vous regardez
//! encore ? ».
//!
//! La VUE de la panne (`outageView`) est sur la porte de la bibliothèque
//! (`library.*`, axe 2). Seules les décisions PURES sont ici. Ce qui tient un état dans le temps
//! (le portillon de panne, le magasin du réglage, celui de l'essai, l'état de
//! Jellyfin) reste une `struct` du cœur : il lui faut une place dans le
//! contexte, comme au moteur hors ligne (demandé à l'axe 1).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::recovery::{
    self, AvPlayerErrorKind, JellyfinReturnAction, JellyfinReturnInput, ProducerAction, ProducerDeathInput,
    RecoveryDecision, RecoveryInput, StartupWaitDecision, StartupWaitInput,
};
use crate::playback::still_watching::{self, StillWatchingSession, StillWatchingSettings, StillWatchingTickInput};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackRecoveryIntent {
    /// La lecture a calé ou échoué : la cause, la sonde, la relance.
    #[serde(rename = "decideRecovery")]
    DecideRecovery(Box<RecoveryInput>),
    /// Jellyfin est revenu : reprendre, ou ROUVRIR le flux (même position,
    /// mêmes pistes, nouvelle session).
    #[serde(rename = "decideJellyfinReturn")]
    DecideJellyfinReturn(Box<JellyfinReturnInput>),
    /// L'ouverture d'un transcodage traîne : l'indice à dire, la sonde à faire.
    #[serde(rename = "decideStartupWait")]
    DecideStartupWait(Box<StartupWaitInput>),
    /// Le remuxeur de l'Apple TV ne répond plus : relancer, ou passer par le serveur.
    #[serde(rename = "decideProducerDeath")]
    DecideProducerDeath(Box<ProducerDeathInput>),
    /// De quelle famille est cette erreur d'AVPlayer.
    #[serde(rename = "classifyAvPlayerError")]
    ClassifyAvPlayerError {
        #[serde(default)]
        #[ts(optional = nullable)]
        code: Option<f64>,
        text: String,
        loopback: bool,
    },
    /// Le réglage de « Vous regardez encore ? », rendu complet et sain.
    #[serde(rename = "normalizeStillWatchingSettings")]
    NormalizeStillWatchingSettings {
        /// Ce qui a été relu du stockage ou reçu du serveur ; absent : rien de lu.
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        raw: Value,
    },
    /// Un pas du minuteur : la session, et ce qui vient de se passer.
    #[serde(rename = "stillWatchingStep")]
    StillWatchingStep {
        #[serde(default)]
        #[ts(optional = nullable)]
        session: Option<StillWatchingSession>,
        step: StillWatchingStepKind,
        now: f64,
    },
}

/// Ce qui vient de se passer pour le minuteur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum StillWatchingStepKind {
    /// Le temps passe (lecture en cours ou non, réglage du moment).
    Tick { input: StillWatchingTickInput },
    /// L'utilisateur a touché à la télécommande, à la souris, à l'écran.
    Activity,
    /// Il a répondu « oui, je regarde ».
    Continue,
    /// Il a choisi de mettre en pause tout de suite.
    PauseNow,
}

/// La session du minuteur après un pas, et s'il faut mettre en pause.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingStep {
    pub session: StillWatchingSession,
    /// La session a-t-elle changé (un client ne redessine que dans ce cas) ?
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackRecoveryAnswer {
    #[serde(rename = "decideRecovery")]
    DecideRecovery(Box<RecoveryDecision>),
    #[serde(rename = "decideJellyfinReturn")]
    DecideJellyfinReturn(JellyfinReturnAction),
    #[serde(rename = "decideStartupWait")]
    DecideStartupWait(Box<StartupWaitDecision>),
    #[serde(rename = "decideProducerDeath")]
    DecideProducerDeath(ProducerAction),
    #[serde(rename = "classifyAvPlayerError")]
    ClassifyAvPlayerError(AvPlayerErrorKind),
    #[serde(rename = "normalizeStillWatchingSettings")]
    NormalizeStillWatchingSettings(Box<StillWatchingSettings>),
    #[serde(rename = "stillWatchingStep")]
    StillWatchingStep(Box<StillWatchingStep>),
}

pub fn handle(intent: PlaybackRecoveryIntent) -> Result<PlaybackRecoveryAnswer, Refusal> {
    Ok(match intent {
        PlaybackRecoveryIntent::DecideRecovery(input) => {
            PlaybackRecoveryAnswer::DecideRecovery(Box::new(recovery::decide_recovery(&input)))
        }
        PlaybackRecoveryIntent::DecideJellyfinReturn(input) => {
            PlaybackRecoveryAnswer::DecideJellyfinReturn(recovery::decide_jellyfin_return(&input))
        }
        PlaybackRecoveryIntent::DecideStartupWait(input) => {
            PlaybackRecoveryAnswer::DecideStartupWait(Box::new(recovery::decide_startup_wait(&input)))
        }
        PlaybackRecoveryIntent::DecideProducerDeath(input) => {
            PlaybackRecoveryAnswer::DecideProducerDeath(recovery::decide_producer_death(&input))
        }
        PlaybackRecoveryIntent::ClassifyAvPlayerError { code, text, loopback } => {
            PlaybackRecoveryAnswer::ClassifyAvPlayerError(recovery::classify_av_player_error(code, &text, loopback))
        }
        PlaybackRecoveryIntent::NormalizeStillWatchingSettings { raw } => {
            let settings = still_watching::normalize_still_watching_settings(&raw);
            PlaybackRecoveryAnswer::NormalizeStillWatchingSettings(Box::new(settings))
        }
        PlaybackRecoveryIntent::StillWatchingStep { session, step, now } => {
            let before = session.unwrap_or_else(still_watching::initial_still_watching_session);
            let after = match step {
                StillWatchingStepKind::Tick { input } => still_watching::still_watching_tick(&before, &input),
                StillWatchingStepKind::Activity => still_watching::still_watching_activity(&before, now),
                StillWatchingStepKind::Continue => still_watching::still_watching_continue(now),
                StillWatchingStepKind::PauseNow => still_watching::still_watching_pause_now(&before, now),
            };
            PlaybackRecoveryAnswer::StillWatchingStep(Box::new(StillWatchingStep {
                changed: after != before,
                session: after,
            }))
        }
    })
}

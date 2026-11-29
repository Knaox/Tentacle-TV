//! L'essai de « Vous regardez encore ? » (`trial.rs`) en attente de sa
//! lecture : armé depuis les Réglages, lu par le lecteur à la lecture
//! suivante. Jamais stocké : un redémarrage de l'application l'oublie.
//!
//! Portage à l'identique de `playback/stillWatchingTrialStore.ts`
//! (api-client). Le singleton de module devient un état que l'appelant
//! possède ; la minuterie qui l'éteint au bout de son délai devient
//! `expire_at`, l'heure à laquelle rappeler `expire`. Chaque geste dit s'il
//! faut prévenir les abonnés (les Réglages) : `notify`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::session::{StillWatchingPhase, StillWatchingSession, StillWatchingTickInput, still_watching_tick};
use super::trial::{
    StillWatchingTrial, arm_still_watching_trial, still_watching_trial_live, still_watching_trial_remaining_ms,
    with_still_watching_trial,
};

/// Ce qu'un geste sur l'essai demande à l'appelant.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingTrialOutcome {
    /// Les abonnés sont à prévenir.
    pub notify: bool,
    /// L'heure à laquelle rappeler `expire` ; `null` : aucune minuterie.
    pub expire_at: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingTrialStore {
    trial: Option<StillWatchingTrial>,
    /// La minuterie qui éteint un essai oublié, armée jusqu'à cette heure.
    expire_at: Option<f64>,
}

impl StillWatchingTrialStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// L'heure à laquelle rappeler `expire`.
    pub fn expire_at(&self) -> Option<f64> {
        self.expire_at
    }

    fn outcome(&self, notify: bool) -> StillWatchingTrialOutcome {
        StillWatchingTrialOutcome {
            notify,
            expire_at: self.expire_at,
        }
    }

    /// Pose (ou retire) l'essai : la minuterie d'avant tombe, les abonnés
    /// sont TOUJOURS prévenus — même quand rien n'était armé.
    fn set_trial(&mut self, next: Option<StillWatchingTrial>, now: f64) -> StillWatchingTrialOutcome {
        self.trial = next;
        let remaining = still_watching_trial_remaining_ms(next.as_ref(), now);
        self.expire_at = (next.is_some() && remaining > 0.0).then_some(now + remaining);
        self.outcome(true)
    }

    /// L'essai en attente de sa lecture, ou `None` (éteint, consommé, jamais armé).
    pub fn read(&self, now: f64) -> Option<StillWatchingTrial> {
        self.trial.filter(|trial| still_watching_trial_live(Some(trial), now))
    }

    /// La question vient d'être posée pendant l'essai : il a servi.
    pub fn consume(&mut self, now: f64) -> StillWatchingTrialOutcome {
        if self.trial.is_none() {
            return self.outcome(false);
        }
        self.set_trial(None, now)
    }

    /// Un battement du minuteur, l'essai compris : la question avancée tant
    /// qu'il vit, puis l'essai consommé au battement qui la POSE. Le reste —
    /// décompte, pause à l'expiration, reprise — est le minuteur réel, au
    /// réglage du compte.
    pub fn tick(
        &mut self,
        session: &StillWatchingSession,
        input: &StillWatchingTickInput,
    ) -> (StillWatchingSession, StillWatchingTrialOutcome) {
        let live = self.read(input.now);
        let settings = with_still_watching_trial(&input.settings, live.as_ref(), input.now);
        let next = still_watching_tick(session, &StillWatchingTickInput { settings, ..*input });
        let asked = session.phase != StillWatchingPhase::Asking && next.phase == StillWatchingPhase::Asking;
        let outcome = if live.is_some() && asked {
            self.consume(input.now)
        } else {
            self.outcome(false)
        };
        (next, outcome)
    }

    /// Pour les bancs et les tests : aucun essai.
    pub fn reset(&mut self, now: f64) -> StillWatchingTrialOutcome {
        self.set_trial(None, now)
    }

    /// Un essai est posé (vivant ou non) : ce que lisent les Réglages.
    pub fn read_armed(&self) -> bool {
        self.trial.is_some()
    }

    /// Armer l'essai (un seul : réarmer repart de zéro).
    pub fn arm_now(&mut self, now: f64) -> StillWatchingTrialOutcome {
        self.set_trial(Some(arm_still_watching_trial(now)), now)
    }

    /// Renoncer à l'essai.
    pub fn cancel(&mut self, now: f64) -> StillWatchingTrialOutcome {
        self.set_trial(None, now)
    }

    /// L'échéance `expire_at` est arrivée : l'essai oublié s'éteint, et le
    /// dit. Sans minuterie armée : rien.
    pub fn expire(&mut self, now: f64) -> StillWatchingTrialOutcome {
        if self.expire_at.is_none() {
            return self.outcome(false);
        }
        self.set_trial(None, now)
    }
}

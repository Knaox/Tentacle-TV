//! Le PORTILLON des erreurs d'un lecteur pendant une panne de Jellyfin — la
//! même règle pour le web (et webOS), le bureau et le mobile.
//!
//! Portage à l'identique de `playback/outageGate.ts` (api-client) ; la
//! décision est dans `jellyfin_return.rs` :
//!  - Jellyfin en panne (dit par le serveur) : une erreur de lecture n'a
//!    qu'une cause, déjà dite par le message — elle est TUE (ni diagnostic,
//!    ni écran d'erreur, ni bascule de moteur), et retenue ;
//!  - Jellyfin revenu : la lecture qui a tenu sur sa réserve CONTINUE, rien
//!    ne se recharge. Le flux ne se rouvre que si la lecture n'avait pas
//!    démarré ou s'il est mort pendant la panne ;
//!  - après le retour (`RETURN_WATCH_MS`), la première erreur, ou une image
//!    arrêtée plus de `RETURN_STALL_MS`, rouvre le flux — une fois par
//!    retour ; la suivante est un vrai problème, diagnostiqué.
//!
//! La fabrique du TypeScript (minuterie et dépendances injectées) devient un
//! ÉTAT que l'appelant possède : chaque méthode reçoit l'heure et l'état de
//! Jellyfin lus à l'instant, et rend ce qu'il faut faire. La minuterie
//! devient `wake_at`, l'échéance à laquelle rappeler `wake` (`None` : aucune) ;
//! la vérification du moteur (`streamLost`, parfois une promesse) devient un
//! bon (`OutageReturnCheck`) à rendre par `stream_checked`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::jellyfin_return::{
    JellyfinReturnAction, JellyfinReturnInput, ReturnStallInput, decide_jellyfin_return, return_stall_deadline,
    within_return_watch,
};
use super::js_math::js_max;
use super::outage_copy::PlaybackJellyfinHealthState;

/// Pourquoi le flux est rouvert — liste fermée ; `outage_gate_log_line` en
/// tire la ligne du journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OutageReopenReason {
    NotStarted,
    FailedDuringOutage,
    EngineStreamEnded,
    ErrorAfterReturn,
    StalledAfterReturn,
}

/// Le bon d'un retour dont le moteur doit dire s'il a perdu son flux : ce que
/// la décision avait sous les yeux quand Jellyfin est revenu.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutageReturnCheck {
    /// L'heure de CE retour : une réponse arrivée après un autre retour ne vaut plus.
    pub at: f64,
    pub started: bool,
    pub failed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum OutageGateAction {
    /// Rien à faire.
    None,
    /// Jellyfin est en panne : l'erreur est tue, et retenue.
    Silenced,
    /// Rouvrir le flux à la même position, mêmes pistes, nouvelle session.
    Reopen { reason: OutageReopenReason },
    /// Le chemin ordinaire d'une erreur : diagnostic, écran, gestes.
    Diagnose,
    /// Jellyfin revenu : lecture gardée, rien n'est rechargé.
    Kept,
    /// Demander au moteur s'il a perdu son flux SANS erreur (mpv :
    /// `mpv_stream_lost`), puis rendre sa réponse à `stream_checked`.
    CheckStream { check: OutageReturnCheck },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutageGateOutcome {
    pub action: OutageGateAction,
    /// L'échéance à laquelle rappeler `wake` ; `null` : aucune minuterie.
    pub wake_at: Option<f64>,
}

/// La ligne que le portillon écrit dans la console du lecteur pour une décision.
pub fn outage_gate_log_line(action: &OutageGateAction) -> Option<String> {
    let why = match action {
        OutageGateAction::Kept => {
            return Some("[panne] Jellyfin revenu : lecture gardée, rien n'est rechargé".to_owned());
        }
        OutageGateAction::Reopen { reason } => match reason {
            OutageReopenReason::NotStarted => "lecture pas encore démarrée",
            OutageReopenReason::FailedDuringOutage => "flux perdu pendant la panne",
            OutageReopenReason::EngineStreamEnded => "flux fini avant la fin (moteur)",
            OutageReopenReason::ErrorAfterReturn => "erreur après le retour",
            OutageReopenReason::StalledAfterReturn => "image arrêtée après le retour",
        },
        _ => return None,
    };
    Some(format!("[panne] flux rouvert : {why}"))
}

/// L'état du portillon d'UN lecteur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutageGate {
    failed_during_outage: bool,
    returned_at: Option<f64>,
    reopened: bool,
    stalled_since: Option<f64>,
    /// La minuterie de l'image arrêtée, armée jusqu'à cette heure.
    wake_at: Option<f64>,
}

impl OutageGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// L'échéance armée : l'heure à laquelle rappeler `wake`.
    pub fn wake_at(&self) -> Option<f64> {
        self.wake_at
    }

    fn outcome(&self, action: OutageGateAction) -> OutageGateOutcome {
        OutageGateOutcome {
            action,
            wake_at: self.wake_at,
        }
    }

    fn disarm(&mut self) {
        self.wake_at = None;
    }

    fn reopen_once(&mut self, reason: OutageReopenReason) -> OutageGateAction {
        self.reopened = true;
        self.disarm();
        OutageGateAction::Reopen { reason }
    }

    /// Jellyfin de nouveau en panne : la fenêtre d'après-retour se referme
    /// (mesuré : une 2e panne y rouvrait le flux).
    fn down(&mut self, state: PlaybackJellyfinHealthState) -> bool {
        if state == PlaybackJellyfinHealthState::Up {
            return false;
        }
        self.returned_at = None;
        self.disarm();
        true
    }

    /// Une image arrêtée après le retour : rouvrir si elle ne repart pas d'elle-même.
    fn arm_stall(&mut self, now: f64, state: PlaybackJellyfinHealthState) {
        self.disarm();
        if self.down(state) {
            return;
        }
        let stall = ReturnStallInput {
            now,
            returned_at: self.returned_at,
            stalled_since: self.stalled_since,
            reopened: self.reopened,
        };
        if let Some(deadline) = return_stall_deadline(&stall) {
            self.wake_at = Some(now + js_max(0.0, deadline - now));
        }
    }

    /// Le lecteur rapporte une erreur.
    pub fn report(&mut self, now: f64, state: PlaybackJellyfinHealthState) -> OutageGateOutcome {
        if self.down(state) {
            self.failed_during_outage = true;
            return self.outcome(OutageGateAction::Silenced);
        }
        if !self.reopened && within_return_watch(now, self.returned_at) {
            let action = self.reopen_once(OutageReopenReason::ErrorAfterReturn);
            return self.outcome(action);
        }
        self.outcome(OutageGateAction::Diagnose)
    }

    /// Jellyfin vient de revenir (`recoveries` a changé). `started` : une
    /// image était affichée ; `engine_checks_stream` : le moteur sait dire
    /// s'il a perdu son flux sans erreur — il n'est interrogé (`CheckStream`)
    /// que pour une lecture démarrée dont aucune erreur n'a été tue.
    pub fn recovered(
        &mut self,
        now: f64,
        state: PlaybackJellyfinHealthState,
        started: bool,
        engine_checks_stream: bool,
    ) -> OutageGateOutcome {
        self.returned_at = Some(now);
        self.reopened = false;
        let failed = std::mem::take(&mut self.failed_during_outage);
        let check = OutageReturnCheck {
            at: now,
            started,
            failed,
        };
        if started && !failed && engine_checks_stream {
            return self.outcome(OutageGateAction::CheckStream { check });
        }
        self.stream_checked(check, false, now, state)
    }

    /// La réponse du moteur au bon `check` (`lost` : flux perdu ; une
    /// vérification qui échoue vaut `false`).
    pub fn stream_checked(
        &mut self,
        check: OutageReturnCheck,
        lost: bool,
        now: f64,
        state: PlaybackJellyfinHealthState,
    ) -> OutageGateOutcome {
        // Une autre panne, un autre retour, ou déjà rouvert : la réponse arrive trop tard.
        if self.returned_at != Some(check.at) || self.reopened {
            return self.outcome(OutageGateAction::None);
        }
        let decision = decide_jellyfin_return(&JellyfinReturnInput {
            started: check.started,
            failed_during_outage: check.failed,
            stream_lost: Some(lost),
        });
        if decision == JellyfinReturnAction::Reopen {
            let reason = if !check.started {
                OutageReopenReason::NotStarted
            } else if check.failed {
                OutageReopenReason::FailedDuringOutage
            } else {
                OutageReopenReason::EngineStreamEnded
            };
            let action = self.reopen_once(reason);
            return self.outcome(action);
        }
        if self.stalled_since.is_some() {
            self.arm_stall(now, state);
        }
        self.outcome(OutageGateAction::Kept)
    }

    /// Le lecteur attend des données (`true`) ou rejoue (`false`).
    pub fn stalled(&mut self, on: bool, now: f64, state: PlaybackJellyfinHealthState) -> OutageGateOutcome {
        if on {
            self.stalled_since.get_or_insert(now);
            self.arm_stall(now, state);
        } else {
            self.stalled_since = None;
            self.disarm();
        }
        self.outcome(OutageGateAction::None)
    }

    /// L'échéance `wake_at` est arrivée. Sans minuterie armée : rien.
    pub fn wake(&mut self, now: f64, state: PlaybackJellyfinHealthState) -> OutageGateOutcome {
        if self.wake_at.take().is_none() || self.down(state) {
            return self.outcome(OutageGateAction::None);
        }
        if self.stalled_since.is_some() && !self.reopened && within_return_watch(now, self.returned_at) {
            let action = self.reopen_once(OutageReopenReason::StalledAfterReturn);
            return self.outcome(action);
        }
        self.outcome(OutageGateAction::None)
    }

    /// Le lecteur se ferme : plus de minuterie.
    pub fn dispose(&mut self) {
        self.disarm();
    }
}

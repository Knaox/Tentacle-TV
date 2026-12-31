//! Ce qui doit TENIR la plateforme éveillée, au-delà des transferts en vol.
//!
//! Portage à l'identique de la part pure de `core/engineHold.ts` : la lecture
//! de la base (« une relance est-elle programmée ? », `nextRetryDueAt`) reste
//! à l'appelant, qui la donne à `update`.
//!
//! Une file peut n'avoir plus rien en vol et pourtant rien de fini : des
//! titres qu'une extension prépare encore (503 + `Retry-After`), un film dont
//! le flux a été coupé et qui attend sa relance. Le moteur se disait « libre » :
//! Android rendait son service de premier plan, le bureau quittait sa fin de
//! transferts fenêtre fermée — et la relance programmée ne sonnait jamais
//! (constat de Damien, 29/10).
//!
//! Trois faits, notifiés à chaque changement de l'un d'eux :
//! - `transferring` : au moins un transfert en vol ;
//! - `awaitingRetry` : au moins une relance programmée ;
//! - `awaitingServer` : parmi elles, au moins une que le SERVEUR a demandée —
//!   la seule attente qu'une plateforme peut tenir longtemps sans regret.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::network_retry::OfflineAttemptEnd;
use crate::offline::rules::js_math::js_same_value_zero as same_key;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineHoldState {
    pub transferring: bool,
    pub awaiting_retry: bool,
    pub awaiting_server: bool,
}

impl OfflineHoldState {
    /// L'app doit-elle rester en vie, écran éteint ? Des transferts en vol, OU une relance programmée : « suivre les
    /// seuls transferts en vol » éteignait le service d'Android pendant qu'une extension préparait ses titres, et la
    /// relance ne partait jamais.
    pub fn keeps_app(self) -> bool {
        self.transferring || self.awaiting_retry
    }
}

pub const IDLE_HOLD: OfflineHoldState = OfflineHoldState {
    transferring: false,
    awaiting_retry: false,
    awaiting_server: false,
};

#[derive(Clone, Debug, PartialEq)]
pub struct OfflineHoldTracker {
    state: OfflineHoldState,
    /// Les fichiers dont la DERNIÈRE fin est une attente demandée par le
    /// serveur. En mémoire : un redémarrage les redemande.
    server_waits: Vec<f64>,
}

impl Default for OfflineHoldTracker {
    fn default() -> Self {
        Self {
            state: IDLE_HOLD,
            server_waits: Vec::new(),
        }
    }
}

impl OfflineHoldTracker {
    /// La fin d'un essai : une attente du serveur se retient, toute autre fin l'oublie.
    pub fn note_end(&mut self, file_id: f64, end: &OfflineAttemptEnd) {
        if end.is_network_failure() && end.retry_after_ms.is_some() {
            if !self.server_waits.iter().any(|known| same_key(*known, file_id)) {
                self.server_waits.push(file_id);
            }
        } else {
            self.forget(file_id);
        }
    }

    /// Le fichier repart, est mis en pause ou annulé : ce n'est plus une attente.
    pub fn forget(&mut self, file_id: f64) {
        self.server_waits.retain(|known| !same_key(*known, file_id));
    }

    pub fn current(&self) -> OfflineHoldState {
        self.state
    }

    /// Recalcule l'état ; rend le nouvel état À NOTIFIER, `None` s'il n'a pas
    /// changé. `awaiting_retry` : une relance est programmée dans la base.
    pub fn update(&mut self, transferring: bool, awaiting_retry: bool) -> Option<OfflineHoldState> {
        // Plus aucune relance programmée : les attentes retenues ne tiennent plus rien.
        if !awaiting_retry {
            self.server_waits.clear();
        }
        let next = OfflineHoldState {
            transferring,
            awaiting_retry,
            awaiting_server: awaiting_retry && !self.server_waits.is_empty(),
        };
        if next == self.state {
            return None;
        }
        self.state = next;
        Some(next)
    }
}

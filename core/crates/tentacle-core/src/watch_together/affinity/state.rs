//! Ce que le cœur garde de l'affinité de l'appareil : le magasin, ma pile, le choix du type, et la
//! file des appels de la pile (tout passe en SÉRIE, `useAffinityDeck`).

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::deck::AffinityDeckState;
use super::model::{AffinityKind, AffinityKinds, AffinityVerdict};
use super::store::{AffinityStore, Said};
use crate::host::TaskHandle;

/// Un appel de la pile, dans l'ordre : une recharge part toujours après les votes qui la précèdent.
#[derive(Clone, Debug)]
pub(super) enum DeckOp {
    Join {
        generation: u64,
        session: f64,
    },
    Refill {
        generation: u64,
        session: f64,
    },
    Vote {
        generation: u64,
        session: f64,
        key: String,
        verdict: AffinityVerdict,
    },
    Undo {
        generation: u64,
        session: f64,
        key: String,
    },
}

/// La réponse en cours au match (`answering`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityAnswering")]
pub enum Answering {
    Watch,
    Continue,
}

#[derive(Default)]
pub(super) struct AffinityRuntime {
    pub store: AffinityStore,
    pub deck: AffinityDeckState,
    /// La séance de la pile montée (`None` : pas de pile à l'écran).
    pub deck_session: Option<f64>,
    /// Une séance = une génération : ce qui revient d'une séance quittée est jeté.
    pub generation: u64,
    pub error: bool,
    pub save_failed: bool,
    pub refilling: bool,
    pub ops: VecDeque<DeckOp>,
    pub draining: bool,
    /// Sur une page de lecture.
    pub watching: bool,
    /// La salle que l'affinité suit (une autre salle : tout repart de zéro).
    pub group_id: Option<String>,
    pub kinds: Option<AffinityKinds>,
    pub kinds_failed: bool,
    pub kinds_requested: bool,
    pub problem: Option<Said>,
    pub busy_kind: Option<AffinityKind>,
    pub answering: Option<Answering>,
    pub notice_timer: Option<TaskHandle>,
}

impl AffinityRuntime {
    /// La salle quittée ou changée : plus de séance, plus de pile.
    pub fn reset(&mut self) {
        let generation = self.generation + 1;
        let group_id = self.group_id.take();
        let watching = self.watching;
        // Une boucle de la file peut être en vol : elle reste la seule (la génération jette son résultat).
        let draining = self.draining;
        if let Some(timer) = self.notice_timer.take() {
            timer.cancel();
        }
        let mut store = std::mem::take(&mut self.store);
        store.reset();
        *self = Self {
            store,
            generation,
            group_id,
            watching,
            draining,
            ..Self::default()
        };
    }

    /// La carte du dessus, s'il y en a une.
    pub fn top(&self) -> Option<&Value> {
        self.deck.queue.first()
    }
}

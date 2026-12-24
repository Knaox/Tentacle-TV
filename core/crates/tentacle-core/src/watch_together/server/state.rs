//! Ce que le cœur garde de la séance d'un appareil AVEC un serveur Tentacle.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::model::{WtElsewhere, WtRoomState};
use super::super::presentation::WtAccess;
use super::super::room_state::{WtAction, WtState, reduce};
use crate::host::TaskHandle;

/// Une invitation ENVOYÉE par l'hôte, sans réponse encore — la salle la montre
/// (« Alice · invitation envoyée ») jusqu'à la réponse, l'arrivée de la
/// personne, ou la fin de la salle. En mémoire seulement (comme avant).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtPendingInvite")]
pub struct PendingInvite {
    pub user_id: String,
    pub username: String,
    pub has_avatar: bool,
    /// Le repère de sa photo (`WtMember::avatar_tag`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_tag: Option<String>,
    pub sent_at: f64,
}

#[derive(Default)]
pub struct WtServer {
    /// La séance est ouverte (un écran l'a demandée) ; `false` : inerte.
    pub(super) running: bool,
    /// Abonné une fois pour toutes au canal du serveur (le canal ne sait pas désabonner).
    pub(super) listening: bool,
    /// Le canal s'est déjà ouvert une fois : l'ouverture suivante est une REconnexion.
    pub(super) seen_open: bool,
    pub(super) state: WtState,
    pub(super) elsewhere: Option<WtElsewhere>,
    pub(super) pending: Vec<PendingInvite>,
    /// Le titre choisi seul, qui attend dans la salle (`program`) ; rien une fois un titre lancé.
    pub(in crate::watch_together) program: Option<String>,
    /// Un titre attend, que ce compte n'a pas le droit de voir (dit par le serveur, sans le nommer).
    pub(super) program_hidden: bool,
    /// L'accès du compte ; `None` tant qu'il n'est pas connu (rien ne s'ouvre).
    pub(super) access: Option<WtAccess>,
    /// Anti-rafale des messages : clé → dernière fois dite (ms).
    pub(super) bursts: BTreeMap<String, f64>,
    /// Les pings d'horloge le temps d'une séance de lecture (la cadence du moteur).
    pub(super) sampling: Option<TaskHandle>,
}

impl WtServer {
    pub(in crate::watch_together) fn room(&self) -> Option<&WtRoomState> {
        self.state.room.as_ref()
    }

    /// Applique une action au réducteur ; les invitations envoyées suivent la salle.
    pub(super) fn apply(&mut self, action: WtAction) {
        let before = self.state.room.as_ref().map(|room| room.group_id.clone());
        self.state = reduce(std::mem::take(&mut self.state), action);
        let after = self.state.room.as_ref();
        if after.map(|room| &room.group_id) != before.as_ref() {
            // Une autre salle, ou plus de salle : les invitations d'avant ne la concernent pas.
            self.pending.clear();
            self.program = None;
            self.program_hidden = false;
        }
        if let Some(room) = after {
            // Arrivé dans la salle : l'invitation a abouti.
            self.pending.retain(|pending| room.member(&pending.user_id).is_none());
            // Dans la salle, l'avis « ailleurs » ne vaut plus.
            self.elsewhere = None;
        }
    }

    /// Le titre qui attend dans la salle change ; `None` : plus rien n'attend.
    pub(in crate::watch_together) fn put_on(&mut self, item_id: Option<String>) {
        self.program = item_id;
        self.program_hidden = false;
    }

    /// Faux : ce message se tait (le même, dit il y a moins de `window_ms`).
    pub(super) fn may_say(&mut self, burst_key: Option<&str>, now: f64, window_ms: f64) -> bool {
        let Some(key) = burst_key else { return true };
        let last = self.bursts.get(key).copied().unwrap_or(f64::NEG_INFINITY);
        if now - last < window_ms {
            return false;
        }
        self.bursts.insert(key.to_owned(), now);
        true
    }
}

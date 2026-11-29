//! La SONDE du banc de trace (tests seulement) : elle tient la place des
//! résolveurs de sources — une source demandée ATTEND que le test y réponde,
//! comme une vraie réponse du réseau qui tarde — et note ce que le lecteur
//! dit aux extensions (anticipation, titre écouté au bout).
//!
//! C'est la couture du lecteur TypeScript (`SourceResolvers`,
//! `prefetchExternal`, `externalPlayed`) : le rejeu de sa trace passe par là.

use std::cell::RefCell;

use super::sources::Resolved;
use crate::host::sync::{SlotSender, slot};

#[derive(Default)]
pub struct Probe {
    /// Les sources demandées, dans l'ordre : « lib:<id> », « ext:<clé>:<intention> ».
    pub asked: RefCell<Vec<String>>,
    /// Celles qui attendent encore leur réponse, par clé de titre.
    waiting: RefCell<Vec<(String, SlotSender<Resolved>)>>,
    pub prefetch: RefCell<Vec<String>>,
    pub played: RefCell<Vec<String>>,
}

impl Probe {
    /// Une source est demandée : elle arrivera quand le test le dira.
    pub async fn ask(&self, label: String, track_key: &str) -> Resolved {
        let (sender, receiver) = slot();
        self.asked.borrow_mut().push(label);
        self.waiting.borrow_mut().push((track_key.to_owned(), sender));
        receiver.await.unwrap_or(Resolved::None)
    }

    /// Répond à la plus ancienne demande en attente pour ce titre.
    pub fn answer(&self, track_key: &str, resolved: Resolved) {
        let mut waiting = self.waiting.borrow_mut();
        let at = waiting
            .iter()
            .position(|(key, _)| key == track_key)
            .unwrap_or_else(|| panic!("aucune source demandée pour {track_key}"));
        let (_, sender) = waiting.remove(at);
        drop(waiting);
        sender.fill(resolved);
    }
}

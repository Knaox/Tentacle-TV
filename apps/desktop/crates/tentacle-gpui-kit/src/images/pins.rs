//! Les images ÉPINGLÉES (I-6) : la photo du compte dans la barre du haut. Une boîte épinglée
//! (`ImageBox::pinned`) tient un EMPLACEMENT nommé ; l'image de l'emplacement n'est jamais évincée,
//! et quand l'adresse change (photo changée, profil ouvert, hors ligne : la copie du disque), la
//! dernière BONNE image reste peinte jusqu'à ce que la nouvelle soit décodée — jamais l'initiale
//! entre les deux (« épileptique »). L'ancienne n'est désépinglée qu'à ce moment : elle redevient
//! une image ordinaire, que l'éviction rend.
use std::collections::HashMap;

use gpui::{App, Window};

use super::pipeline::{Entry, ImagePipeline, ImageStatus};
use super::types::key_of;

/// Emplacement → (clé, adresse) de sa dernière image PRÊTE.
#[derive(Default)]
pub(crate) struct Pins {
    by_slot: HashMap<String, (u64, String)>,
}

impl Pins {
    /// Cette clé est-elle l'image d'un emplacement ? (Quelques emplacements : un parcours suffit.)
    pub(super) fn holds(&self, key: u64) -> bool {
        self.by_slot.values().any(|(pinned, _)| *pinned == key)
    }
}

impl ImagePipeline {
    /// L'image reste-t-elle (jamais évincée) ? En service, ou ÉPINGLÉE.
    pub(super) fn keeps(&self, key: u64, entry: &Entry) -> bool {
        self.in_service(entry) || self.pins.holds(key)
    }

    /// Demande `uri` pour l'emplacement `slot` (à chaque rendu de la boîte) et rend l'adresse à
    /// PEINDRE : `uri` si elle est prête (elle devient l'image de l'emplacement), sinon la dernière
    /// bonne image de l'emplacement, tant qu'elle est prête ; à défaut, `uri`.
    pub fn fetch_pinned(&mut self, slot: &str, uri: String, window: &mut Window, cx: &mut App) -> String {
        let _ = self.fetch(uri.clone(), window, cx);
        self.settle_pin(slot, uri)
    }

    /// La décision de `fetch_pinned`, une fois l'image demandée.
    pub(super) fn settle_pin(&mut self, slot: &str, uri: String) -> String {
        if matches!(self.status(&uri), ImageStatus::Ready { .. }) {
            self.pins.by_slot.insert(slot.to_owned(), (key_of(&uri), uri.clone()));
            return uri;
        }
        match self.pins.by_slot.get(slot) {
            Some((_, kept)) if matches!(self.status(kept), ImageStatus::Ready { .. }) => kept.clone(),
            _ => uri,
        }
    }
}

#[cfg(test)]
#[path = "pins_tests.rs"]
mod tests;

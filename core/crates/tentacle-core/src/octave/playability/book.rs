//! Les états de lisibilité APPRIS après coup (le sondage de l'extension, un
//! refus au moment de lire) et les titres GARDÉS sur l'appareil —
//! `octave/playabilityPatch.ts`. Gardés par clé de titre, bornés.
//!
//! Le TypeScript les tenait dans des variables de module ; ici c'est un état
//! que l'appelant possède (un cœur peut servir plusieurs comptes).

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Au-delà, les plus anciens sont oubliés.
pub const LEARNED_MAX: usize = 2_000;

/// Un état appris : `playable` (« yes », « no », « unknown ») et son mot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct PlayabilityPatch {
    pub playable: String,
    #[serde(default)]
    #[ts(optional)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct PlayabilityBook {
    learned: HashMap<String, (u64, PlayabilityPatch)>,
    /// L'ordre d'apprentissage : rang → clé (le plus ancien en tête).
    order: BTreeMap<u64, String>,
    next_rank: u64,
    kept: HashSet<String>,
}

impl PlayabilityBook {
    /// Des états appris, par clé (une `Map` côté TypeScript : chaque clé une
    /// fois) : gardés, et ceux qui CHANGENT sont rendus, dans l'ordre donné,
    /// pour être dits à qui écoute.
    pub fn announce(
        &mut self,
        states: impl IntoIterator<Item = (String, PlayabilityPatch)>,
    ) -> Vec<(String, PlayabilityPatch)> {
        let mut changed: Vec<(String, PlayabilityPatch)> = Vec::new();
        for (key, patch) in states {
            // « unknown » n'est pas un état appris : rien à garder ni à dire.
            if patch.playable == "unknown" {
                continue;
            }
            if self.learned.get(&key).is_some_and(|(_, before)| *before == patch) {
                continue;
            }
            if let Some((rank, _)) = self.learned.remove(&key) {
                self.order.remove(&rank);
            }
            self.next_rank += 1;
            self.order.insert(self.next_rank, key.clone());
            self.learned.insert(key.clone(), (self.next_rank, patch.clone()));
            // Une clé dite deux fois dans le même lot : la dernière valeur, à sa première place.
            match changed.iter_mut().find(|(known, _)| *known == key) {
                Some(entry) => entry.1 = patch,
                None => changed.push((key, patch)),
            }
        }
        while self.learned.len() > LEARNED_MAX {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            self.learned.remove(&oldest);
        }
        changed
    }

    pub fn learned(&self, key: &str) -> Option<&PlayabilityPatch> {
        self.learned.get(key).map(|(_, patch)| patch)
    }

    /// Les titres gardés sur l'appareil (la recherche de copie de l'application).
    pub fn set_kept(&mut self, keys: impl IntoIterator<Item = String>) {
        self.kept = keys.into_iter().collect();
    }

    pub fn is_kept(&self, key: &str) -> bool {
        self.kept.contains(key)
    }
}

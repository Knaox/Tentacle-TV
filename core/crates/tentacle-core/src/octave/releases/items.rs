//! LES TITRES à verser dans une playlist, et les requêtes qu'ils font : ceux de la bibliothèque par suites, un titre d'ailleurs
//! seul, chacun à sa place.

use serde_json::Value;

/// La création et l'ajout en acceptent autant au plus par requête.
const BATCH: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Library(String),
    External(String),
}

/// Les titres d'un album : ceux de la bibliothèque, et ceux que l'extension sait ajouter.
pub(super) fn items_of(album: &Value, adds: impl Fn(&Value) -> bool) -> Vec<Item> {
    let tracks = album["tracks"].as_array().into_iter().flatten();
    tracks
        .filter_map(|track| {
            let own = track["jellyfinId"]
                .as_str()
                .filter(|_| track["availability"] == "library");
            match (own, track["external"]["id"].as_str()) {
                (Some(id), _) => Some(Item::Library(id.to_owned())),
                (None, Some(id)) if adds(track) => Some(Item::External(id.to_owned())),
                _ => None,
            }
        })
        .collect()
}

/// Une suite de titres de la bibliothèque (une requête), ou un titre d'ailleurs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Run {
    Library(Vec<String>),
    External(String),
}

pub(super) fn runs_of(items: Vec<Item>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for item in items {
        match (item, runs.last_mut()) {
            (Item::Library(id), Some(Run::Library(ids))) if ids.len() < BATCH => ids.push(id),
            (Item::Library(id), _) => runs.push(Run::Library(vec![id])),
            (Item::External(id), _) => runs.push(Run::External(id)),
        }
    }
    runs
}

impl Run {
    pub fn len(&self) -> usize {
        match self {
            Self::Library(ids) => ids.len(),
            Self::External(_) => 1,
        }
    }
}

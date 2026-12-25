//! « RETIRER DE CET APPAREIL » (vague 4M, M-14) : sur la fiche d'un film, d'un épisode, d'une saison
//! ou d'une série, et sur la carte qui s'ouvre — là où « déjà sur l'appareil » se dit. Ce que le geste
//! retire : TOUT ce que l'appareil tient du titre (copie complète, transfert en route ou en échec —
//! le moteur annule d'abord ce qui écrit encore) ; une saison, une série : chacun de leurs épisodes.
//! Le geste ne s'offre que si une copie COMPLÈTE est là (ce que dit le vert « sur cet appareil ») ;
//! ce qui n'est qu'en route se gère depuis les transferts.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;

/// Ce que vise le geste.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
#[ts(export, rename = "OfflineRemovalTarget")]
pub enum RemovalTarget {
    /// Un film ou un épisode.
    Item(String),
    /// Tous les épisodes gardés d'une saison.
    Season(String),
    /// Tous les épisodes gardés d'une série.
    Series(String),
}

impl RemovalTarget {
    fn covers(&self, entry: &OfflineListEntry) -> bool {
        let is = |field: &Option<String>, id: &str| field.as_deref() == Some(id);
        match self {
            Self::Item(id) => entry.file.item_id == *id,
            Self::Season(id) => is(&entry.season_id, id),
            Self::Series(id) => is(&entry.series_id, id),
        }
    }
}

/// Les fichiers à retirer, dans l'ordre de la liste, chacun une fois (un transfert annulé n'a plus
/// rien sur l'appareil : il ne se retire pas).
pub fn files_to_remove(entries: &[OfflineListEntry], target: &RemovalTarget) -> Vec<i64> {
    let mut files: Vec<i64> = Vec::new();
    for entry in entries.iter().filter(|entry| target.covers(entry)) {
        if entry.file.status != OfflineStatus::Canceled && !files.contains(&entry.file.id) {
            files.push(entry.file.id);
        }
    }
    files
}

/// Le geste s'offre-t-il ? Une copie COMPLÈTE au moins, dans ce que vise le geste.
pub fn removal_offered(entries: &[OfflineListEntry], target: &RemovalTarget) -> bool {
    entries
        .iter()
        .any(|entry| target.covers(entry) && entry.file.status == OfflineStatus::Complete)
}

/// Combien de titres (films, épisodes) le geste retire — la confirmation le dit.
pub fn removal_count(entries: &[OfflineListEntry], target: &RemovalTarget) -> usize {
    let mut items: Vec<&str> = entries
        .iter()
        .filter(|entry| target.covers(entry) && entry.file.status != OfflineStatus::Canceled)
        .map(|entry| entry.file.item_id.as_str())
        .collect();
    items.sort_unstable();
    items.dedup();
    items.len()
}

//! Épisode précédent / suivant parmi les titres GARDÉS — logique pure.
//!
//! Portage à l'identique de `catalog/localEpisodeNav.ts` (offline-core). Sans
//! serveur, la seule liste disponible — et la seule pertinente, puisqu'un
//! épisode absent de l'appareil serait illisible — est celle des titres
//! gardés du compte. La navigation traverse les saisons, comme en ligne.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entry::{OfflineCatalogEntry, truthy};
use super::offline_groups::by_episode_number;

/// L'épisode voisin : de quoi alimenter le titre, le code SxxEyy et la
/// navigation (un `MediaItem` minimal, champs de Jellyfin).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export, optional_fields)]
pub struct OfflineEpisodeItem {
    pub id: String,
    pub name: String,
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_number: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_index_number: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_time_ticks: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLocalEpisodeNavigation {
    pub previous_episode: Option<OfflineEpisodeItem>,
    pub next_episode: Option<OfflineEpisodeItem>,
}

fn same_series(a: &OfflineCatalogEntry, b: &OfflineCatalogEntry) -> bool {
    match (truthy(a.series_id.as_deref()), truthy(b.series_id.as_deref())) {
        (Some(a), Some(b)) => a == b,
        _ => a.series_name.as_deref().unwrap_or("") == b.series_name.as_deref().unwrap_or(""),
    }
}

fn to_media_item(entry: &OfflineCatalogEntry) -> OfflineEpisodeItem {
    OfflineEpisodeItem {
        id: entry.item_id.clone(),
        name: entry.title_or_empty().to_owned(),
        r#type: "Episode".to_owned(),
        series_name: entry.series_name.clone(),
        series_id: entry.series_id.clone(),
        season_id: entry.season_id.clone(),
        index_number: entry.index_number,
        parent_index_number: entry.parent_index_number,
        run_time_ticks: entry.runtime_ticks,
    }
}

/// Épisodes adjacents parmi les titres COMPLETS de la même série.
pub fn find_adjacent_local_episodes(
    entries: &[OfflineCatalogEntry],
    item_id: Option<&str>,
) -> OfflineLocalEpisodeNavigation {
    let none = OfflineLocalEpisodeNavigation::default();
    let Some(item_id) = truthy(item_id) else { return none };
    let episodes = entries.iter().filter(|entry| entry.is_complete() && entry.is_episode());
    let Some(current) = episodes.clone().find(|entry| entry.item_id == item_id) else {
        return none;
    };
    let mut siblings: Vec<&OfflineCatalogEntry> = episodes.filter(|entry| same_series(entry, current)).collect();
    siblings.sort_by(|a, b| by_episode_number(a, b));
    let Some(index) = siblings.iter().position(|entry| entry.item_id == item_id) else {
        return none;
    };
    OfflineLocalEpisodeNavigation {
        previous_episode: index
            .checked_sub(1)
            .and_then(|before| siblings.get(before))
            .map(|entry| to_media_item(entry)),
        next_episode: siblings.get(index + 1).map(|entry| to_media_item(entry)),
    }
}

//! « Derniers ajouts » — le regroupement des épisodes d'une même série, ce
//! qu'une carte regroupée dit apporter, et l'accueil d'un compte sans titre.
//! Portage à l'identique de `groupLatestByRuns` (api-client `mediaFilters.ts`),
//! de `packages/shared/src/utils/latestAdditions.ts` et de
//! `packages/shared/src/home/emptyLibrary.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{LibraryView, MediaItem, UserItemData};
use crate::library::js_uri::encode_uri_component;

/// La série d'un ÉPISODE, si elle est dite.
fn episode_series(item: &MediaItem) -> Option<&str> {
    if item.r#type != "Episode" {
        return None;
    }
    item.series_id.as_deref().filter(|id| !id.is_empty())
}

/// Les épisodes CONSÉCUTIFS d'une même série deviennent UNE carte, la série,
/// qui dit combien d'épisodes sont arrivés ; un épisode isolé garde sa vignette.
pub fn group_latest_by_runs(items: &[MediaItem], limit: usize) -> Vec<MediaItem> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < items.len() && out.len() < limit {
        let item = &items[at];
        let Some(series) = episode_series(item) else {
            out.push(item.clone());
            at += 1;
            continue;
        };
        let mut end = at + 1;
        while end < items.len() && items[end].r#type == "Episode" && items[end].series_id.as_deref() == Some(series) {
            end += 1;
        }
        let run = &items[at..end];
        if run.len() > 1 {
            let all_played = run
                .iter()
                .all(|episode| episode.user_data.as_ref().and_then(|data| data.played) == Some(true));
            out.push(MediaItem {
                id: series.to_owned(),
                name: item.series_name.clone().unwrap_or_else(|| item.name.clone()),
                r#type: "Series".to_owned(),
                recently_added_count: Some(run.len() as i32),
                user_data: Some(UserItemData {
                    playback_position_ticks: Some(0),
                    play_count: Some(0),
                    is_favorite: Some(false),
                    played: Some(all_played),
                    ..UserItemData::default()
                }),
                ..MediaItem::default()
            });
        } else {
            out.push(item.clone());
        }
        at = end;
    }
    out
}

/// Un morceau de la légende d'une carte regroupée : une clé i18n, et son
/// compte s'il y en a un.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LatestAdditionsPart {
    /// `cards:newSeries`, `cards:newSeasons`, `cards:newEpisodes`, `cards:episodeCount`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub count: Option<i32>,
}

/// Ce qu'une carte des « Derniers ajouts » dit apporter ; `None` : rien à dire.
pub fn latest_additions_caption(item: &MediaItem) -> Option<Vec<LatestAdditionsPart>> {
    let part = |key, count| LatestAdditionsPart { key, count };
    if let Some(additions) = &item.latest_additions {
        let episodes = additions.episode_count;
        let counted = (episodes > 0).then(|| part("cards:episodeCount", Some(episodes)));
        if additions.new_series {
            return Some(std::iter::once(part("cards:newSeries", None)).chain(counted).collect());
        }
        let seasons = additions.new_season_numbers.len() as i32;
        if seasons > 0 {
            return Some(
                std::iter::once(part("cards:newSeasons", Some(seasons)))
                    .chain(counted)
                    .collect(),
            );
        }
        return (episodes > 0).then(|| vec![part("cards:newEpisodes", Some(episodes))]);
    }
    let count = item.recently_added_count.unwrap_or(0);
    (count > 1).then(|| vec![part("cards:newEpisodes", Some(count))])
}

/// Ce qui sépare deux morceaux de la légende.
pub const LATEST_ADDITIONS_SEPARATOR: &str = "\u{00A0}· ";

/// La saison sur laquelle la fiche de la série s'ouvre.
pub fn latest_additions_season_id(item: &MediaItem) -> Option<&str> {
    item.latest_additions
        .as_ref()
        .and_then(|additions| additions.latest_season_id.as_deref())
}

/// Le paramètre d'adresse de la fiche qui porte cette saison.
pub const DETAIL_SEASON_PARAM: &str = "season";

/// Le compte n'a AUCUN titre : toutes ses bibliothèques sont vides (et
/// comptées). Sans bibliothèque connue (`None`) : on ne sait pas, donc non.
pub fn library_has_no_titles(libraries: Option<&[LibraryView]>) -> bool {
    const VIDEO_COLLECTIONS: [&str; 4] = ["movies", "tvshows", "mixed", "boxsets"];
    let Some(libraries) = libraries else { return false };
    libraries.iter().all(|library| {
        let video = library
            .collection_type
            .as_deref()
            .is_none_or(|kind| kind.is_empty() || VIDEO_COLLECTIONS.contains(&kind));
        let count = if video {
            library.recursive_item_count.or(library.child_count)
        } else {
            library.child_count
        };
        count == Some(0)
    })
}

/// La fin d'adresse de la fiche d'une carte regroupée : `?season=<id>`, ou rien.
pub fn latest_additions_detail_query(item: &MediaItem) -> String {
    match latest_additions_season_id(item).filter(|id| !id.is_empty()) {
        Some(season_id) => format!("?{DETAIL_SEASON_PARAM}={}", encode_uri_component(season_id)),
        None => String::new(),
    }
}

//! LES TUILES du bilan des favoris — `FavoritesOverview.tsx` de l'ancien web :
//! quatre compteurs CROISÉS, pour que chaque tuile dise ce que son clic
//! montrerait. Films et séries se comptent sous le STATUT choisi ; « à
//! reprendre » et « pas encore vus » sous le TYPE choisi. « Pas encore vus »
//! réunit ce qui est à reprendre et ce qui n'a jamais été lancé (le filtre
//! `IsUnplayed` de la collection dit la même chose).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::favorites::{FavoriteWatchState, favorite_watch_state};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FavoritesTiles {
    pub movies: usize,
    pub series: usize,
    pub resume: usize,
    pub not_played: usize,
}

/// `kind` : « all », « Movie » ou « Series » ; `status` : `IsResumable`, `IsUnplayed` ou rien.
pub fn favorites_tiles(items: &[MediaItem], kind: &str, status: Option<&str>) -> FavoritesTiles {
    let under_status = |item: &&MediaItem| match status {
        Some("IsResumable") => favorite_watch_state(item) == FavoriteWatchState::Resume,
        Some("IsUnplayed") => favorite_watch_state(item) != FavoriteWatchState::Played,
        _ => true,
    };
    let under_kind = |item: &&MediaItem| kind == "all" || item.r#type == kind;
    let count_type = |wanted: &str| {
        items
            .iter()
            .filter(under_status)
            .filter(|item| item.r#type == wanted)
            .count()
    };
    let count_state = |keep: fn(FavoriteWatchState) -> bool| {
        items
            .iter()
            .filter(under_kind)
            .filter(|item| keep(favorite_watch_state(item)))
            .count()
    };
    FavoritesTiles {
        movies: count_type("Movie"),
        series: count_type("Series"),
        resume: count_state(|state| state == FavoriteWatchState::Resume),
        not_played: count_state(|state| state != FavoriteWatchState::Played),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(id: &str, kind: &str, data: serde_json::Value) -> MediaItem {
        serde_json::from_value(json!({ "Id": id, "Name": id, "Type": kind, "UserData": data })).expect("titre")
    }

    fn sample() -> Vec<MediaItem> {
        vec![
            item("vu", "Movie", json!({ "Played": true })),
            item("encours", "Movie", json!({ "PlaybackPositionTicks": 10 })),
            item("neuf", "Movie", json!({})),
            item("serie-entamee", "Series", json!({ "PlayCount": 2 })),
            item("serie-neuve", "Series", json!({})),
        ]
    }

    #[test]
    fn without_a_choice_each_tile_counts_the_whole_collection() {
        let tiles = favorites_tiles(&sample(), "all", None);
        assert_eq!(
            tiles,
            FavoritesTiles {
                movies: 3,
                series: 2,
                resume: 2,
                not_played: 4
            }
        );
    }

    #[test]
    fn types_follow_the_chosen_status_and_states_follow_the_chosen_type() {
        let resumable = favorites_tiles(&sample(), "all", Some("IsResumable"));
        assert_eq!((resumable.movies, resumable.series), (1, 1));
        let unplayed = favorites_tiles(&sample(), "all", Some("IsUnplayed"));
        assert_eq!((unplayed.movies, unplayed.series), (2, 2));
        let series = favorites_tiles(&sample(), "Series", None);
        assert_eq!((series.resume, series.not_played), (1, 2));
        // Le type choisi ne réduit pas les tuiles de type, ni le statut celles d'état.
        assert_eq!((series.movies, series.series), (3, 2));
        assert_eq!((resumable.resume, resumable.not_played), (2, 4));
    }
}

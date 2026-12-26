//! CE QU'UNE LIGNE DIT D'UN TITRE dans Ma liste : à droite où l'on en est, sinon combien il dure ; sous le nom, son année,
//! ce qu'il est, son genre. Des clés à traduire, et des durées déjà écrites. PUR.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::tile::length;
use crate::jellyfin::models::MediaItem;
use crate::library::account::watchlist::{RemainingInfo, WatchStage, WatchlistRowFacts};
use crate::library::search::search_labels::SearchText;

/// Un titre sans durée connue (une série) a le ruban d'un épisode.
const EPISODE_MINUTES: f64 = 45.0;
/// Le ruban le plus court se voit encore.
const SHORTEST: f64 = 0.03;

/// Ce que dure un titre, pour la longueur de son ruban.
pub fn minutes(item: &MediaItem) -> f64 {
    (item.run_time_ticks.filter(|ticks| *ticks > 0)).map_or(EPISODE_MINUTES, |ticks| ticks as f64 / 600_000_000.0)
}

/// La longueur d'un ruban, contre le plus long de la liste.
pub fn share(minutes: f64, longest: f64) -> f64 {
    (minutes / longest.max(1.0)).clamp(SHORTEST, 1.0)
}

/// Une ligne de Ma liste, prête à écrire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallRow {
    pub stage: WatchStage,
    /// La jauge, 0 à 1 ; absente : pas commencé.
    pub progress: Option<f64>,
    /// « Reste 52 min », « Terminé », « 2 h 08 » ; `null` : rien à dire.
    pub state: Option<SearchText>,
    /// « 1958 », « Série », « Thriller » : un morceau chacun.
    pub meta: Vec<SearchText>,
    /// La longueur de son ruban, 0 à 1 : celle du film, contre le plus long de la liste.
    pub share: f64,
}

/// « Reste 52 min », « 3 épisodes restants ».
pub fn left(remaining: &RemainingInfo) -> SearchText {
    match *remaining {
        RemainingInfo::Episodes { value } => {
            SearchText::key("watchlist:remainingEpisodes", &[("count", value.to_string())])
        }
        RemainingInfo::Minutes { value } => {
            let time = length((value * 600_000_000.0) as i64).unwrap_or_default();
            SearchText::key("mue:scene.left", &[("time", time)])
        }
    }
}

/// Où l'on en est, sinon combien le titre dure.
pub fn state(item: &MediaItem, facts: &WatchlistRowFacts) -> Option<SearchText> {
    match facts.stage {
        WatchStage::Watched => Some(SearchText::key("watchlist:finished", &[])),
        WatchStage::InProgress => facts.remaining.as_ref().map(left),
        WatchStage::New => (item.run_time_ticks)
            .filter(|_| item.r#type == "Movie")
            .and_then(length)
            .map(SearchText::text),
    }
}

/// L'année, « Série » si ce n'est pas un film, le premier genre.
pub fn meta(item: &MediaItem) -> Vec<SearchText> {
    let genre = item.genres.as_ref().and_then(|genres| genres.first().cloned());
    [
        item.production_year.map(|year| SearchText::text(year.to_string())),
        (item.r#type != "Movie").then(|| SearchText::key("common:series", &[])),
        genre.map(SearchText::text),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn row(item: &MediaItem, facts: &WatchlistRowFacts, longest: f64) -> WallRow {
    WallRow {
        stage: facts.stage,
        progress: facts.progress.map(|percent| percent / 100.0),
        state: state(item, facts),
        meta: meta(item),
        share: share(minutes(item), longest),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::library::account::watchlist::watchlist_row_facts;

    fn said(item: serde_json::Value) -> (String, Vec<String>) {
        let item: MediaItem = serde_json::from_value(item).unwrap();
        let word = |text: SearchText| match (text.key, text.text) {
            (Some(key), _) => text
                .params
                .iter()
                .fold(key, |out, param| format!("{out} {}", param.value)),
            (None, text) => text.unwrap_or_default(),
        };
        let row = row(&item, &watchlist_row_facts(&item), 128.0);
        (
            row.state.map(word).unwrap_or_default(),
            row.meta.into_iter().map(word).collect(),
        )
    }

    #[test]
    fn a_line_says_where_one_is_else_how_long_it_lasts() {
        let film = |data: serde_json::Value| {
            json!({ "Id": "f", "Name": "Vertigo", "Type": "Movie", "ProductionYear": 1958, "Genres": ["Thriller"],
                "RunTimeTicks": 128_i64 * 600_000_000, "UserData": data })
        };
        let (state, meta) = said(film(json!({})));
        assert_eq!(
            (state.as_str(), meta),
            ("2 h 08", vec!["1958".to_owned(), "Thriller".to_owned()])
        );
        assert_eq!(said(film(json!({ "Played": true }))).0, "watchlist:finished");
        let going = film(json!({ "PlaybackPositionTicks": 76_i64 * 600_000_000, "PlayedPercentage": 59.4 }));
        assert_eq!(said(going).0, "mue:scene.left 52 min");
        let series = json!({ "Id": "s", "Name": "Dark", "Type": "Series",
            "UserData": { "PlayCount": 2, "UnplayedItemCount": 3 } });
        let (state, meta) = said(series);
        assert_eq!(
            (state.as_str(), meta),
            ("watchlist:remainingEpisodes 3", vec!["common:series".to_owned()])
        );
    }
}

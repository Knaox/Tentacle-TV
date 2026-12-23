//! LA PAGE DES TITRES GARDÉS et la liste des transferts (vague 4M, M-14) : un épisode s'y dit
//! « S2 · É5 — titre de l'épisode », et les lignes se rangent par série puis par saison puis par
//! numéro — les films d'abord, par titre. La vue ne fait qu'écrire la clé i18n choisie ici.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::rules::js_collate::js_locale_compare;

/// Le libellé d'une ligne : la clé i18n et ce qu'elle porte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "OfflineKeptLine")]
pub struct KeptLine {
    /// `downloads:episodeLine` (« S2 · É5 — titre »), `downloads:episodeLineSeries` (la série
    /// devant, hors de sa section), ou `None` : le titre seul (un film, un épisode sans numéros).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub key: Option<crate::wire::FixedStr>,
    pub series: String,
    pub season: i64,
    pub episode: i64,
    pub title: String,
}

/// Le nom d'une ligne ; `in_series` : dans la section de sa série, qui ne se répète pas.
pub fn kept_line(entry: &OfflineListEntry, in_series: bool) -> KeptLine {
    let title = entry.title.clone().unwrap_or_else(|| entry.file.item_id.clone());
    let series = entry.series_name.clone().unwrap_or_default();
    let numbers = entry.index_number.zip(entry.parent_index_number);
    let (key, season, episode) = match (numbers, entry.series_name.is_some()) {
        (Some((episode, season)), true) => {
            let key = if in_series {
                "downloads:episodeLine"
            } else {
                "downloads:episodeLineSeries"
            };
            (Some(key), season, episode)
        }
        _ => (None, 0, 0),
    };
    // Sans numéros, l'épisode hors de sa section garde sa série devant (« Série — titre », d'avant).
    let title = match (key, entry.series_name.as_deref(), in_series) {
        (None, Some(series), false) => format!("{series} — {title}"),
        _ => title,
    };
    KeptLine {
        key,
        series,
        season,
        episode,
        title,
    }
}

/// Un numéro absent se range après les autres.
fn number_order(a: Option<i64>, b: Option<i64>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// L'ordre des lignes : les films (par titre), puis chaque série (par nom), saison, numéro.
pub fn kept_order(a: &OfflineListEntry, b: &OfflineListEntry) -> Ordering {
    let title = |entry: &OfflineListEntry| entry.title.clone().unwrap_or_default();
    match (&a.series_name, &b.series_name) {
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(left), Some(right)) => js_locale_compare(left, right)
            .then_with(|| number_order(a.parent_index_number, b.parent_index_number))
            .then_with(|| number_order(a.index_number, b.index_number)),
        (None, None) => Ordering::Equal,
    }
    .then_with(|| js_locale_compare(&title(a), &title(b)))
    .then_with(|| a.file.id.cmp(&b.file.id))
}

/// Les séries d'une liste, dans l'ordre de `kept_order`, chacune une fois.
pub fn kept_series(entries: &[&OfflineListEntry]) -> Vec<String> {
    let mut names: Vec<String> = entries.iter().filter_map(|entry| entry.series_name.clone()).collect();
    names.sort_by(|a, b| js_locale_compare(a, b));
    names.dedup();
    names
}

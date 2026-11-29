//! La PAGE des statistiques prête à afficher : chaque chiffre déjà mis en
//! forme dans la langue du compte (`format`), les traits du profil avec leurs
//! paramètres, les listes (genres, séries, films) avec leurs durées — l'écran
//! n'a qu'à traduire les clés et poser les textes.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::badges::ViewerBadge;
use super::format::{HeroFigure, StatsLocale, format_number, format_percent, format_watch_time, hero_figure};

/// Une ligne de liste : un nom, sa part, sa durée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsShareRow")]
pub struct ShareRow {
    pub key: String,
    pub label: String,
    pub percent: String,
    pub share: f64,
    pub time: String,
}

/// Un titre (série ou film) : son nom, son année, sa durée, ses épisodes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsTitleRow")]
pub struct TitleRow {
    pub id: String,
    pub name: String,
    pub year: Option<f64>,
    pub time: String,
    pub episodes: f64,
}

/// Un trait du profil : sa clé de titre et de détail (`stats:badge_…`), ses paramètres déjà écrits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsBadgeRow")]
pub struct BadgeRow {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub share: String,
    pub count: f64,
    pub label: String,
    pub duration: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatsCounts {
    pub movies: f64,
    pub episodes: f64,
    pub series: f64,
    pub active_days: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatsPage {
    pub hero: HeroFigure,
    pub total_time: String,
    pub movies: String,
    pub episodes: String,
    pub series: String,
    pub active_days: String,
    /// Les comptes bruts, pour le pluriel des libellés.
    pub counts: StatsCounts,
    /// Une période sans rien à raconter (moins d'une minute, aucun titre).
    pub empty: bool,
    pub genres: Vec<ShareRow>,
    pub top_series: Vec<TitleRow>,
    pub movie_list: Vec<TitleRow>,
    pub badges: Vec<BadgeRow>,
    // Les affiches de « Ce que vous aimez » et « À voir », dans l'ordre de `taste.loved` et de
    // `taste.potential.titles` (`posters.rs`) ; posées par la porte, qui connaît le Jellyfin.
    pub taste_posters: Vec<Option<String>>,
    pub potential_posters: Vec<Option<String>>,
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or("").to_owned()
}

fn titles(list: &Value, locale: StatsLocale) -> Vec<TitleRow> {
    list.as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| TitleRow {
                    id: text(&item["id"]),
                    name: text(&item["name"]),
                    year: item["year"].as_f64(),
                    time: format_watch_time(number(&item["seconds"]), locale),
                    episodes: number(&item["episodes"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// La page d'une réponse de `/api/stats/me`, dans la langue du compte.
pub fn page_of(stats: &Value, badges: &[ViewerBadge], locale: StatsLocale) -> StatsPage {
    let totals = &stats["totals"];
    let seconds = number(&totals["seconds"]);
    let count = |field: &str| format_number(number(&totals[field]), locale, 0);
    let genres = stats["genres"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|genre| ShareRow {
                    key: text(&genre["key"]),
                    label: text(&genre["label"]),
                    percent: format_percent(number(&genre["share"]), locale),
                    share: number(&genre["share"]),
                    time: format_watch_time(number(&genre["seconds"]), locale),
                })
                .collect()
        })
        .unwrap_or_default();
    StatsPage {
        hero: hero_figure(seconds, locale),
        total_time: format_watch_time(seconds, locale),
        movies: count("movies"),
        episodes: count("episodes"),
        series: count("series"),
        active_days: count("activeDays"),
        counts: StatsCounts {
            movies: number(&totals["movies"]),
            episodes: number(&totals["episodes"]),
            series: number(&totals["series"]),
            active_days: number(&totals["activeDays"]),
        },
        empty: seconds < 60.0 && number(&totals["movies"]) + number(&totals["episodes"]) == 0.0,
        genres,
        top_series: titles(&stats["topSeries"], locale),
        movie_list: titles(&stats["movies"], locale),
        taste_posters: Vec::new(),
        potential_posters: Vec::new(),
        badges: badges
            .iter()
            .map(|badge| BadgeRow {
                key: badge.key,
                share: badge
                    .share
                    .map(|share| format_percent(share, locale))
                    .unwrap_or_default(),
                count: badge.count.unwrap_or(0.0),
                label: badge.label.clone().unwrap_or_default(),
                duration: badge
                    .seconds
                    .map(|seconds| format_watch_time(seconds, locale))
                    .unwrap_or_default(),
            })
            .collect(),
    }
}

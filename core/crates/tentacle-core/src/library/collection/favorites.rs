//! LA VUE D'ENSEMBLE des favoris : où en est chaque titre, le bilan, et les
//! groupes (par type, par état, par genre, par décennie). Portage à
//! l'identique de `packages/api-client/src/utils/favoritesOverview.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::TextCollation;
use crate::jellyfin::models::MediaItem;
use crate::library::js_num::js_round;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FavoriteWatchState {
    Resume,
    Unplayed,
    Played,
}

impl FavoriteWatchState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Resume => "resume",
            Self::Unplayed => "unplayed",
            Self::Played => "played",
        }
    }
}

pub fn favorite_watch_state(item: &MediaItem) -> FavoriteWatchState {
    let data = item.user_data.as_ref();
    if data.and_then(|d| d.played) == Some(true) {
        return FavoriteWatchState::Played;
    }
    let started = if item.r#type == "Series" {
        data.and_then(|d| d.play_count).unwrap_or(0) > 0
    } else {
        let percent = data.and_then(|d| d.played_percentage).unwrap_or(0.0);
        data.and_then(|d| d.playback_position_ticks).unwrap_or(0) > 0 || (percent > 0.0 && percent < 100.0)
    };
    if started {
        FavoriteWatchState::Resume
    } else {
        FavoriteWatchState::Unplayed
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FavoritesSummary {
    pub total: usize,
    pub movies: usize,
    pub series: usize,
    pub resume: usize,
    pub unplayed: usize,
    pub played: usize,
    /// La durée cumulée des films, en minutes.
    pub movie_minutes: f64,
}

pub fn summarize_favorites(items: &[MediaItem]) -> FavoritesSummary {
    let mut summary = FavoritesSummary {
        total: items.len(),
        ..FavoritesSummary::default()
    };
    for item in items {
        match item.r#type.as_str() {
            "Series" => summary.series += 1,
            "Movie" => {
                summary.movies += 1;
                summary.movie_minutes += js_round(item.run_time_ticks.unwrap_or(0) as f64 / 600_000_000.0);
            }
            _ => {}
        }
        match favorite_watch_state(item) {
            FavoriteWatchState::Resume => summary.resume += 1,
            FavoriteWatchState::Unplayed => summary.unplayed += 1,
            FavoriteWatchState::Played => summary.played += 1,
        }
    }
    summary
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FavoritesGroupMode {
    #[default]
    None,
    Type,
    Status,
    Genre,
    Decade,
}

impl FavoritesGroupMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Type => "type",
            Self::Status => "status",
            Self::Genre => "genre",
            Self::Decade => "decade",
        }
    }
}

/// Le titre d'un groupe : une clé i18n (et ses paramètres), ou un texte tel quel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavoritesGroupLabel {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub key: Option<crate::wire::FixedStr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub params: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavoritesGroup {
    pub key: String,
    pub mode: FavoritesGroupMode,
    /// Ce qui réunit le groupe ; `null` : « sans genre », « sans année ».
    pub value: Option<String>,
    pub items: Vec<MediaItem>,
}

/// Les titres rangés par ce que `key_of` en dit, dans l'ordre de leur première apparition.
fn bucket(items: &[MediaItem], key_of: impl Fn(&MediaItem) -> Option<String>) -> Vec<(Option<String>, Vec<MediaItem>)> {
    let mut buckets: Vec<(Option<String>, Vec<MediaItem>)> = Vec::new();
    for item in items {
        let key = key_of(item);
        match buckets.iter_mut().find(|(known, _)| *known == key) {
            Some((_, list)) => list.push(item.clone()),
            None => buckets.push((key, vec![item.clone()])),
        }
    }
    buckets
}

fn to_groups(
    mode: FavoritesGroupMode,
    mut buckets: Vec<(Option<String>, Vec<MediaItem>)>,
    order: &[Option<String>],
) -> Vec<FavoritesGroup> {
    order
        .iter()
        .filter_map(|wanted| {
            let at = buckets
                .iter()
                .position(|(key, list)| key == wanted && !list.is_empty())?;
            let (value, items) = buckets.remove(at);
            Some(FavoritesGroup {
                key: format!("{}:{}", mode.as_str(), value.as_deref().unwrap_or("other")),
                mode,
                value,
                items,
            })
        })
        .collect()
}

pub async fn group_favorites(
    context: &CoreContext,
    items: &[MediaItem],
    mode: FavoritesGroupMode,
) -> Result<Vec<FavoritesGroup>, Refusal> {
    let named = |names: &[&str]| -> Vec<Option<String>> { names.iter().map(|name| Some((*name).to_owned())).collect() };
    Ok(match mode {
        FavoritesGroupMode::None if items.is_empty() => Vec::new(),
        FavoritesGroupMode::None => vec![FavoritesGroup {
            key: "none".to_owned(),
            mode,
            value: None,
            items: items.to_vec(),
        }],
        FavoritesGroupMode::Type => {
            let buckets = bucket(items, |item| {
                Some(if item.r#type == "Series" { "Series" } else { "Movie" }.to_owned())
            });
            to_groups(mode, buckets, &named(&["Movie", "Series"]))
        }
        FavoritesGroupMode::Status => {
            let buckets = bucket(items, |item| Some(favorite_watch_state(item).as_str().to_owned()));
            to_groups(mode, buckets, &named(&["resume", "unplayed", "played"]))
        }
        FavoritesGroupMode::Genre => {
            let buckets = bucket(items, |item| {
                item.genres
                    .as_ref()
                    .and_then(|genres| genres.iter().find(|genre| !genre.is_empty()).cloned())
            });
            // Les plus gros genres d'abord ; à égalité, l'ordre alphabétique.
            let names: Vec<(String, usize)> = buckets
                .iter()
                .filter_map(|(key, list)| key.clone().map(|name| (name, list.len())))
                .collect();
            let keys = names.iter().map(|(name, _)| name.clone()).collect();
            let order = context
                .services
                .collate(keys, &TextCollation::default().base())
                .await
                .map_err(|error| Refusal(error.code()))?;
            let mut indices: Vec<usize> = (0..names.len()).collect();
            indices.sort_by(|&a, &b| names[b].1.cmp(&names[a].1).then(order.compare(a, b)));
            let mut wanted: Vec<Option<String>> =
                indices.into_iter().map(|index| Some(names[index].0.clone())).collect();
            wanted.push(None);
            to_groups(mode, buckets, &wanted)
        }
        FavoritesGroupMode::Decade => {
            let decade = |item: &MediaItem| {
                item.production_year
                    .filter(|year| *year != 0)
                    .map(|year| (year.div_euclid(10) * 10).to_string())
            };
            let buckets = bucket(items, decade);
            let mut decades: Vec<i64> = buckets
                .iter()
                .filter_map(|(key, _)| key.as_ref()?.parse().ok())
                .collect();
            decades.sort_by(|a, b| b.cmp(a));
            let mut wanted: Vec<Option<String>> = decades.into_iter().map(|decade| Some(decade.to_string())).collect();
            wanted.push(None);
            to_groups(mode, buckets, &wanted)
        }
    })
}

pub fn favorites_group_label(group: &FavoritesGroup) -> FavoritesGroupLabel {
    let keyed = |key| FavoritesGroupLabel {
        key: Some(key),
        params: None,
        text: None,
    };
    let text = |text: &str| FavoritesGroupLabel {
        key: None,
        params: None,
        text: Some(text.to_owned()),
    };
    let value = group.value.as_deref();
    match group.mode {
        FavoritesGroupMode::Type => keyed(if value == Some("Series") {
            "sectionSeries"
        } else {
            "sectionMovie"
        }),
        FavoritesGroupMode::Status => keyed(match value {
            Some("resume") => "sectionResume",
            Some("played") => "sectionPlayed",
            _ => "sectionUnplayed",
        }),
        FavoritesGroupMode::Genre => match value.filter(|name| !name.is_empty()) {
            Some(name) => text(name),
            None => keyed("sectionNoGenre"),
        },
        FavoritesGroupMode::Decade => match value.filter(|decade| !decade.is_empty()) {
            Some(decade) => FavoritesGroupLabel {
                params: Some(BTreeMap::from([("decade".to_owned(), decade.to_owned())])),
                ..keyed("sectionDecade")
            },
            None => keyed("sectionNoYear"),
        },
        FavoritesGroupMode::None => text(""),
    }
}

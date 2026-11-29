//! La NOTE GLOBALE qu'une carte affiche, et l'IDENTITÉ sous laquelle un titre
//! se note. Portage à l'identique de `packages/shared/src/utils/cardRating.ts`
//! et de `packages/api-client/src/utils/ratingIdentity.ts`.
//!
//! Un épisode et une saison montrent la note de leur SÉRIE (portée `series`) :
//! Jellyfin ne la joint pas à l'épisode, la carte dit donc quelle série lui
//! manque (`missing_series_id`) pour qu'on aille la lire.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::text::js_trim;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardRatingScope {
    Item,
    #[default]
    Series,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardRating {
    pub rating: Option<f64>,
    /// La série dont il faut lire la note ; `null` : rien ne manque.
    pub missing_series_id: Option<String>,
}

fn usable(rating: Option<f64>) -> Option<f64> {
    rating.filter(|value| *value > 0.0)
}

fn series_id_for(item: &MediaItem, scope: CardRatingScope) -> Option<&str> {
    let id = match (item.r#type.as_str(), scope) {
        ("Series", _) => Some(item.id.as_str()),
        (_, CardRatingScope::Item) => None,
        ("Episode" | "Season", CardRatingScope::Series) => item.series_id.as_deref(),
        _ => None,
    };
    id.filter(|id| !id.is_empty())
}

pub fn card_rating_for(
    item: &MediaItem,
    scope: CardRatingScope,
    series_ratings: Option<&BTreeMap<String, f64>>,
) -> CardRating {
    let found = |rating| CardRating {
        rating,
        missing_series_id: None,
    };
    let Some(series_id) = series_id_for(item, scope) else {
        return found(usable(item.community_rating));
    };
    let own = if item.r#type == "Series" {
        usable(item.community_rating)
    } else {
        None
    };
    if own.is_some() {
        return found(own);
    }
    let known = usable(series_ratings.and_then(|ratings| ratings.get(series_id)).copied());
    if known.is_some() {
        return found(known);
    }
    CardRating {
        rating: None,
        missing_series_id: Some(series_id.to_owned()),
    }
}

/// Les séries dont la note manque à ces cartes, sans doublon, dans l'ordre.
pub fn missing_series_rating_ids(
    items: &[MediaItem],
    scope: CardRatingScope,
    series_ratings: Option<&BTreeMap<String, f64>>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if let Some(id) = card_rating_for(item, scope, series_ratings).missing_series_id
            && !out.contains(&id)
        {
            out.push(id);
        }
    }
    out
}

/// `Number(text)` pour un nombre écrit en décimal (ou `Infinity`) ; tout le
/// reste est `NaN`. Les écritures `0x…`, `0b…`, `0o…` ne sont pas lues : aucun
/// identifiant TMDB ne s'écrit ainsi.
fn js_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed.trim_start_matches(['+', '-']) {
        "Infinity" if trimmed.len() <= "+Infinity".len() => {
            return if trimmed.starts_with('-') {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            };
        }
        _ => {}
    }
    let decimal = trimmed
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b'.' | b'e' | b'E'));
    if decimal {
        trimmed.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// La clé TMDB d'un titre (`ProviderIds.Tmdb`), si c'est un nombre positif.
pub fn tmdb_id_for_item(item: &MediaItem) -> Option<f64> {
    let tmdb_id = js_number(item.provider_id("Tmdb")?);
    (tmdb_id.is_finite() && tmdb_id > 0.0).then_some(tmdb_id)
}

/// Sous quelle identité un titre se note : « movie », « series », ou
/// « episode » (la clé de la série, la saison, l'épisode).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RatingIdentity {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub media_type: crate::wire::FixedStr,
    pub tmdb_id: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub season_number: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub episode_number: Option<i32>,
}

pub fn rating_identity_for_item(item: &MediaItem) -> Option<RatingIdentity> {
    let tmdb_id = tmdb_id_for_item(item)?;
    let media_type = match item.r#type.as_str() {
        "Movie" => "movie",
        "Series" => "series",
        _ => return None,
    };
    Some(RatingIdentity {
        media_type,
        tmdb_id,
        season_number: None,
        episode_number: None,
    })
}

/// L'identité d'un ÉPISODE : la clé TMDB de sa série, sa saison, son numéro.
pub fn episode_rating_identity_for(episode: &MediaItem, series_tmdb_id: Option<f64>) -> Option<RatingIdentity> {
    // `!seriesTmdbId` : ni absent, ni 0, ni NaN.
    let tmdb_id = series_tmdb_id.filter(|id| *id != 0.0 && !id.is_nan())?;
    if episode.r#type != "Episode" {
        return None;
    }
    Some(RatingIdentity {
        media_type: "episode",
        tmdb_id,
        season_number: Some(episode.parent_index_number?),
        episode_number: Some(episode.index_number?),
    })
}

/// La clé d'une note : « movie:603:0:0 », « episode:1399:2:5 ».
pub fn rating_key(identity: &RatingIdentity) -> String {
    format!(
        "{}:{}:{}:{}",
        identity.media_type,
        identity.tmdb_id,
        identity.season_number.unwrap_or(0),
        identity.episode_number.unwrap_or(0)
    )
}

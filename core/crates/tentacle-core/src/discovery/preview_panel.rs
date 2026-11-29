//! Le BANDEAU de la mini-carte d'aperçu — `previewInfo.ts` (et le logo de `usePreviewArt`) de
//! l'ancien web : ce qu'il dit du titre sous ses actions, lu sur sa FICHE, une fois, à l'ouverture
//! de la mini-carte. Rien d'inconnu n'est écrit. Deux lignes au plus, toujours dans cet ordre :
//!
//!   1. un ÉPISODE (son code et son titre) — sinon les FAITS : année, classification, note
//!      globale, durée (ou saisons), qualité ;
//!   2. un titre COMMENCÉ : sa progression — sinon les faits d'un épisode, ou les GENRES (3).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::trailer_catalog::item_id_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::{ImageBox, image_url_boxed};
use crate::library::cards::markers::format_community_rating;
use crate::library::cards::quality::{QualityBadge, quality_badges_of};
use crate::library::detail::images::resolve_logo_image;
use crate::library::detail::watch_state::format_episode_code_padded;
use crate::library::remote::detail;
use crate::library::remote::fetch::Remote;
use crate::library::remote::hero_text::format_duration;

const MAX_GENRES: usize = 3;
const TICKS_PER_MINUTE: i64 = 600_000_000;
/// Les préfixes de SYSTÈME de classification, jamais un pays (« PG-13 », « TV-MA », « NC-17 »).
const SYSTEMS: [&str; 3] = ["PG-", "TV-", "NC-"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreviewFacts {
    pub year: Option<i32>,
    /// La classification sans le préfixe du pays (« FR-12 » → « 12 ») ; rien pour un « NR ».
    pub rating: Option<String>,
    /// La note GLOBALE, écrite (« 8.2 »).
    pub community: Option<String>,
    /// La durée d'un film ou d'un épisode (« 2h 33min »).
    pub runtime: Option<String>,
    /// Le nombre de saisons d'une série.
    pub seasons: Option<i32>,
    pub quality: Vec<QualityBadge>,
}

/// La progression d'un titre commencé : la part vue, et le temps (minutes sous l'heure).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreviewProgress {
    pub percent: f64,
    /// Sous l'heure : « 54 sur 58 min » (`trailerPreview:progressMinutes`).
    pub watched_minutes: i64,
    pub total_minutes: i64,
    /// Au-delà : « 1h 12min sur 2h 33min » (`trailerPreview:progressTime`).
    pub watched: Option<String>,
    pub total: Option<String>,
}

/// Une ligne du bandeau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum PreviewLine {
    Episode { code: String, title: Option<String> },
    Facts(PreviewFacts),
    Genres(Vec<String>),
    Progress(PreviewProgress),
}

/// Ce que le bandeau montre : le logo (sinon le nom), puis ses deux lignes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreviewPanel {
    pub logo_url: Option<String>,
    pub first: Option<PreviewLine>,
    pub last: Option<PreviewLine>,
}

/// La classification telle qu'elle s'écrit (`previewRatingOf`).
pub fn preview_rating_of(raw: Option<&str>) -> Option<String> {
    let rating = raw?.trim();
    let bytes = rating.as_bytes();
    let country = bytes.len() > 3
        && bytes[0].is_ascii_uppercase()
        && bytes[1].is_ascii_uppercase()
        && bytes[2] == b'-'
        && !bytes[3].is_ascii_whitespace()
        && !SYSTEMS.iter().any(|system| rating.starts_with(system));
    let rating = if country { &rating[3..] } else { rating };
    let unrated = ["nr", "ur", "unrated", "not rated"].contains(&rating.to_lowercase().as_str());
    (!rating.is_empty() && !unrated).then(|| rating.to_owned())
}

/// La progression d'un film ou d'un épisode commencé (`previewProgressOf`).
pub fn preview_progress_of(item: &MediaItem) -> Option<PreviewProgress> {
    if item.r#type != "Movie" && item.r#type != "Episode" {
        return None;
    }
    let data = item.user_data.as_ref()?;
    let total = item.run_time_ticks.unwrap_or(0);
    if data.played == Some(true) || total <= 0 {
        return None;
    }
    let position = data.playback_position_ticks.unwrap_or(0);
    let percent = data.played_percentage.unwrap_or(if position > 0 {
        position as f64 / total as f64 * 100.0
    } else {
        0.0
    });
    if !(percent > 0.0 && percent < 100.0) {
        return None;
    }
    let watched_ticks = if position > 0 {
        position
    } else {
        (total as f64 * percent / 100.0) as i64
    };
    let total_minutes = (total as f64 / TICKS_PER_MINUTE as f64).round() as i64;
    let watched_minutes = (watched_ticks / TICKS_PER_MINUTE).clamp(1, total_minutes.max(1));
    let long = total_minutes >= 60;
    Some(PreviewProgress {
        percent: percent.clamp(2.0, 100.0),
        watched_minutes,
        total_minutes,
        watched: long
            .then(|| format_duration(Some(watched_ticks.max(TICKS_PER_MINUTE))))
            .flatten(),
        total: long.then(|| format_duration(Some(total))).flatten(),
    })
}

fn facts_of(item: &MediaItem, series: bool, episode: bool) -> PreviewFacts {
    PreviewFacts {
        // Un épisode a déjà son année dans sa série : ses faits commencent à la classification.
        year: (!episode).then_some(item.production_year).flatten(),
        rating: preview_rating_of(item.official_rating.as_deref()),
        community: item
            .community_rating
            .filter(|rating| *rating > 0.0)
            .map(format_community_rating),
        runtime: (!series).then(|| format_duration(item.run_time_ticks)).flatten(),
        seasons: series.then_some(item.child_count.filter(|count| *count > 0)).flatten(),
        quality: quality_badges_of(item).unwrap_or_default(),
    }
}

fn facts_empty(facts: &PreviewFacts) -> bool {
    facts.year.is_none()
        && facts.rating.is_none()
        && facts.community.is_none()
        && facts.runtime.is_none()
        && facts.seasons.is_none()
        && facts.quality.is_empty()
}

/// Les deux lignes du bandeau d'un titre (`previewInfoOf` puis `PreviewInfoLines`).
pub fn preview_lines(item: &MediaItem) -> (Option<PreviewLine>, Option<PreviewLine>) {
    let episode = item.r#type == "Episode";
    let series = item.r#type == "Series";
    let facts = facts_of(item, series, episode);
    let first = if episode {
        Some(PreviewLine::Episode {
            code: format_episode_code_padded(item.parent_index_number, item.index_number),
            title: Some(item.name.trim().to_owned()).filter(|name| !name.is_empty()),
        })
    } else {
        (!facts_empty(&facts)).then(|| PreviewLine::Facts(facts.clone()))
    };
    let genres: Vec<String> = item
        .genres
        .clone()
        .unwrap_or_default()
        .into_iter()
        .take(MAX_GENRES)
        .collect();
    let last = if let Some(progress) = preview_progress_of(item) {
        Some(PreviewLine::Progress(progress))
    } else if episode {
        (!facts_empty(&facts)).then_some(PreviewLine::Facts(facts))
    } else {
        (!genres.is_empty()).then_some(PreviewLine::Genres(genres))
    };
    (first, last)
}

/// Le bandeau d'un titre de la bibliothèque : sa fiche lue chez Jellyfin, son logo (500 de
/// large, comme la bannière) et ses lignes. L'identifiant part dans une adresse : il se lit avant.
pub async fn preview_panel(context: &CoreContext, item_id: &str) -> Result<PreviewPanel, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let id = serde_json::Value::from(item_id);
    let item_id = item_id_of(Some(&id)).ok_or(Refusal("invalid_item_id"))?;
    let remote = Remote::open(context)?;
    let item = detail::item(&remote, &item_id)
        .await
        .map_err(|error| Refusal(error.code()))?;
    let logo_url = resolve_logo_image(&item).map(|logo| {
        image_url_boxed(
            &remote.jellyfin,
            &logo.id,
            "Logo",
            ImageBox::width(500),
            Some(90),
            Some(&logo.tag),
        )
    });
    let (first, last) = preview_lines(&item);
    Ok(PreviewPanel { logo_url, first, last })
}

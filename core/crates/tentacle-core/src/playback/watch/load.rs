//! Le titre et ses épisodes voisins, demandés à Jellyfin par la route de la
//! session (`context.jellyfin()`), puis mis en forme (`media.rs`).
//!
//! Les voisins : TOUS les épisodes de la série, dans l'ordre de Jellyfin
//! (`useEpisodeNavigation` : saisons comprises) ; un voisin manquant n'est pas
//! une erreur.

use serde_json::Value;

use super::WatchItem;
use super::byline::byline_of;
use super::chapters::chapters_of;
use super::media::{
    audio_tracks, episode_card, logo_url, playback_titles, poster_url, resume_start_seconds, subtitle_tracks,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinError, JellyfinRequest};
use crate::playback::address::{MediaAddressing, is_path_id};
use crate::playback::device::film_frame_rate;
use crate::playback::trickplay::{TrickplayManifest, pick_best_trickplay_width};

const TICKS_PER_SECOND: f64 = 10_000_000.0;

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

/// Les épisodes de la série d'un épisode ; `None` si Jellyfin ne répond pas.
async fn series_episodes(jellyfin: &JellyfinClient, series_id: &str, user_id: &str) -> Option<Vec<Value>> {
    if !is_path_id(series_id) {
        return None;
    }
    let request = JellyfinRequest::get(format!("/Shows/{series_id}/Episodes"))
        .query("userId", user_id)
        .query("Fields", "Overview,PrimaryImageAspectRatio")
        .query("EnableImageTypes", "Primary,Thumb")
        .query("ImageTypeLimit", "1");
    let page: Value = jellyfin.fetch(request).await.ok()?;
    page.get("Items").and_then(Value::as_array).cloned()
}

/// Le titre ; refus fermés : `invalid_item_id`, `no_session`, `not_found`, `unreachable`.
pub async fn load_watch_item(context: &CoreContext, item_id: &str) -> Result<WatchItem, Refusal> {
    if !is_path_id(item_id) {
        return Err(Refusal("invalid_item_id"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let jellyfin = context.jellyfin()?;
    let request = JellyfinRequest::get(format!("/Items/{item_id}")).query("userId", session.user.id.as_str());
    let item: Value = jellyfin.fetch(request).await.map_err(|error| match error {
        JellyfinError::NotFound => Refusal("not_found"),
        JellyfinError::Unauthorized | JellyfinError::Forbidden => Refusal("forbidden"),
        _ => Refusal("unreachable"),
    })?;
    let addressing = MediaAddressing::from_access(jellyfin.access().clone());
    let is_episode = text(&item, "Type") == Some("Episode");
    let (title, episode_line) = playback_titles(&item);

    let source = item.get("MediaSources").and_then(|sources| sources.get(0));
    let media_source_id = source.and_then(|source| text(source, "Id")).map(str::to_owned);
    let streams: Vec<Value> = source
        .and_then(|source| source.get("MediaStreams"))
        .or_else(|| item.get("MediaStreams"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let subtitles = match &media_source_id {
        Some(source_id) => subtitle_tracks(&streams, &addressing, item_id, source_id),
        None => Vec::new(),
    };

    let (mut previous_episode, mut next_episode) = (None, None);
    if is_episode
        && let Some(series_id) = text(&item, "SeriesId")
        && let Some(episodes) = series_episodes(&jellyfin, series_id, &session.user.id).await
        && let Some(at) = episodes.iter().position(|episode| text(episode, "Id") == Some(item_id))
    {
        previous_episode = at
            .checked_sub(1)
            .and_then(|before| episode_card(&addressing, &episodes[before]));
        next_episode = episodes.get(at + 1).and_then(|after| episode_card(&addressing, after));
    }

    let manifest: Option<TrickplayManifest> = item
        .get("Trickplay")
        .and_then(|manifest| serde_json::from_value(manifest.clone()).ok());
    let trickplay = pick_best_trickplay_width(manifest.as_ref(), media_source_id.as_deref(), None);

    Ok(WatchItem {
        item_id: item_id.to_owned(),
        trickplay,
        title,
        episode_line,
        byline: byline_of(&item),
        is_episode,
        series_id: text(&item, "SeriesId").filter(|_| is_episode).map(str::to_owned),
        season_id: text(&item, "SeasonId").filter(|_| is_episode).map(str::to_owned),
        runtime_seconds: item
            .get("RunTimeTicks")
            .and_then(Value::as_f64)
            .map(|ticks| ticks / TICKS_PER_SECOND),
        resume_seconds: resume_start_seconds(&item),
        poster_url: poster_url(&addressing, &item),
        logo_url: logo_url(&addressing, &item),
        audio_tracks: audio_tracks(&streams),
        subtitle_tracks: subtitles,
        default_audio_index: source
            .and_then(|source| source.get("DefaultAudioStreamIndex"))
            .and_then(Value::as_f64),
        default_subtitle_index: source
            .and_then(|source| source.get("DefaultSubtitleStreamIndex"))
            .and_then(Value::as_f64),
        media_source_id,
        previous_episode,
        next_episode,
        chapters: chapters_of(&item),
        frame_rate: film_frame_rate(&streams),
        item,
    })
}

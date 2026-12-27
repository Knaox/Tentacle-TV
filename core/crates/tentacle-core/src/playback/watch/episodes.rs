//! LE PANNEAU « ÉPISODES » du lecteur : les saisons de la série en onglets,
//! les épisodes de la saison montrée, celui qu'on regarde marqué. Tout est
//! prêt à afficher (code, durée, vignette, « vu », avancement) : l'écran ne
//! lit ni `UserData` ni adresse.
//!
//! Sans les sources des épisodes, comme l'ancien web (`EpisodeSelectorPanel` :
//! une longue saison pesait 2,7 Mo avec, 0,3 sans). La saison montrée : celle
//! qu'on demande, sinon celle de l'épisode en lecture, sinon la première.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::media::{episode_code, thumb_url};
use super::season_name::distinct_season_name;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinError, JellyfinRequest};
use crate::playback::address::{MediaAddressing, is_path_id};
use crate::playback::tracking::minutes_to_go;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// Au-delà de trente jours, une durée est une donnée fausse (`formatDuration`).
const MAX_DURATION_SECONDS: f64 = 30.0 * 86_400.0;

/// Une saison, en onglet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackEpisodesSeason")]
pub struct EpisodesSeason {
    pub id: String,
    pub name: String,
    /// La saison montrée.
    pub selected: bool,
    /// La saison de l'épisode en lecture.
    pub playing: bool,
    /// Son numéro (0 : les épisodes spéciaux) ; `null` : Jellyfin n'en a pas, `name` la nomme.
    pub number: Option<f64>,
    /// Son nom quand il dit plus que son numéro (« Livre un : L'Eau »).
    pub own_name: Option<String>,
    pub episode_count: Option<f64>,
    /// Tous ses épisodes sont vus.
    pub watched: bool,
}

/// Un épisode, en ligne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackEpisodesRow")]
pub struct EpisodesRow {
    pub item_id: String,
    /// « S01E02 ».
    pub code: String,
    pub title: String,
    /// « 45min », « 1h 05min ».
    pub runtime: Option<String>,
    pub image_url: Option<String>,
    /// L'avancement d'un épisode entamé (0 à 100) ; `null` : pas entamé, ou vu.
    pub progress_percent: Option<f64>,
    pub watched: bool,
    /// L'épisode en lecture.
    pub playing: bool,
    /// Son rang dans la saison.
    pub number: Option<f64>,
    /// Ce qu'il reste d'un épisode entamé, en minutes entières (une au moins).
    pub remaining_minutes: Option<f64>,
    /// Son résumé, demandé par `overviews`.
    pub overview: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackEpisodesPanel")]
pub struct EpisodesPanel {
    pub series_id: String,
    /// La saison montrée ; `null` : une série sans saison.
    pub season_id: Option<String>,
    /// Les onglets ; l'écran n'en montre que s'il y en a plusieurs.
    pub seasons: Vec<EpisodesSeason>,
    pub episodes: Vec<EpisodesRow>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

/// « 45min », « 1h 05min » (`formatDuration` de shared) ; rien sans durée.
pub fn runtime_label(ticks: Option<f64>) -> Option<String> {
    let ticks = ticks.filter(|ticks| *ticks > 0.0)?;
    let total = (ticks / TICKS_PER_SECOND).floor();
    if total > MAX_DURATION_SECONDS {
        return None;
    }
    let (hours, minutes) = (
        (total / 3600.0).floor() as u64,
        ((total % 3600.0) / 60.0).floor() as u64,
    );
    Some(if hours > 0 {
        format!("{hours}h {minutes:02}min")
    } else {
        format!("{minutes}min")
    })
}

/// Les minutes qui restent d'un épisode entamé à `percent`.
fn remaining_minutes(episode: &Value, percent: f64) -> Option<f64> {
    let runtime = episode
        .get("RunTimeTicks")
        .and_then(Value::as_f64)
        .filter(|ticks| *ticks > 0.0)?;
    let position = episode
        .pointer("/UserData/PlaybackPositionTicks")
        .and_then(Value::as_f64)
        .filter(|ticks| *ticks > 0.0)
        .unwrap_or(runtime * percent / 100.0);
    minutes_to_go(runtime, position)
}

fn row(addressing: &MediaAddressing, episode: &Value, playing_item_id: &str) -> Option<EpisodesRow> {
    let id = text(episode, "Id")?;
    let watched = episode.pointer("/UserData/Played").and_then(Value::as_bool) == Some(true);
    let progress = episode
        .pointer("/UserData/PlayedPercentage")
        .and_then(Value::as_f64)
        .filter(|percent| !watched && *percent > 0.0)
        .map(|percent| percent.min(100.0));
    Some(EpisodesRow {
        item_id: id.to_owned(),
        code: episode_code(episode),
        title: text(episode, "Name").unwrap_or("").to_owned(),
        runtime: runtime_label(episode.get("RunTimeTicks").and_then(Value::as_f64)),
        image_url: thumb_url(addressing, episode),
        progress_percent: progress,
        watched,
        playing: id == playing_item_id,
        number: episode.get("IndexNumber").and_then(Value::as_f64),
        remaining_minutes: progress.and_then(|percent| remaining_minutes(episode, percent)),
        overview: text(episode, "Overview").map(|overview| overview.trim().to_owned()),
    })
}

async fn items(jellyfin: &JellyfinClient, request: JellyfinRequest) -> Result<Vec<Value>, Refusal> {
    let page: Value = jellyfin.fetch(request).await.map_err(|error| match error {
        JellyfinError::NotFound => Refusal("not_found"),
        JellyfinError::Unauthorized | JellyfinError::Forbidden => Refusal("forbidden"),
        _ => Refusal("unreachable"),
    })?;
    Ok(page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default())
}

/// La saison montrée : celle demandée, sinon celle de l'épisode en lecture, sinon la première.
fn shown_season<'a>(seasons: &'a [Value], asked: Option<&str>, playing: Option<&str>) -> Option<&'a str> {
    let known = |wanted: Option<&str>| {
        let wanted = wanted?;
        seasons
            .iter()
            .filter_map(|season| text(season, "Id"))
            .find(|id| *id == wanted)
    };
    known(asked)
        .or_else(|| known(playing))
        .or_else(|| seasons.first().and_then(|season| text(season, "Id")))
}

/// Le panneau ; refus fermés : `invalid_item_id`, `no_session`, `not_found`, `forbidden`, `unreachable`.
pub async fn load_episodes_panel(
    context: &CoreContext,
    series_id: &str,
    season_id: Option<&str>,
    playing_item_id: &str,
    playing_season_id: Option<&str>,
    overviews: bool,
) -> Result<EpisodesPanel, Refusal> {
    if !is_path_id(series_id) || season_id.is_some_and(|id| !is_path_id(id)) {
        return Err(Refusal("invalid_item_id"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let jellyfin = context.jellyfin()?;
    let user_id = session.user.id.as_str();
    let seasons = items(
        &jellyfin,
        JellyfinRequest::get(format!("/Shows/{series_id}/Seasons")).query("userId", user_id),
    )
    .await?;
    let shown = shown_season(&seasons, season_id, playing_season_id).map(str::to_owned);
    let mut request = JellyfinRequest::get(format!("/Shows/{series_id}/Episodes"))
        .query("userId", user_id)
        .query(
            "Fields",
            if overviews {
                "Overview,PrimaryImageAspectRatio"
            } else {
                "PrimaryImageAspectRatio"
            },
        )
        .query("EnableImageTypes", "Primary")
        .query("ImageTypeLimit", "1");
    if let Some(season) = &shown {
        request = request.query("seasonId", season.as_str());
    }
    let episodes = items(&jellyfin, request).await?;
    let addressing = MediaAddressing::from_access(jellyfin.access().clone());
    Ok(EpisodesPanel {
        series_id: series_id.to_owned(),
        seasons: seasons
            .iter()
            .filter_map(|season| {
                let id = text(season, "Id")?;
                let number = season.get("IndexNumber").and_then(Value::as_f64);
                let count = season.get("RecursiveItemCount").or_else(|| season.get("ChildCount"));
                let episode_count = count.and_then(Value::as_f64);
                Some(EpisodesSeason {
                    number,
                    own_name: number.and_then(|number| distinct_season_name(number, text(season, "Name"))),
                    episode_count,
                    // Une saison vide n'est pas « vue ».
                    watched: season.pointer("/UserData/Played").and_then(Value::as_bool) == Some(true)
                        && episode_count != Some(0.0),
                    id: id.to_owned(),
                    name: text(season, "Name").unwrap_or("").to_owned(),
                    selected: Some(id) == shown.as_deref(),
                    playing: Some(id) == playing_season_id,
                })
            })
            .collect(),
        season_id: shown,
        episodes: episodes
            .iter()
            .filter_map(|episode| row(&addressing, episode, playing_item_id))
            .collect(),
    })
}

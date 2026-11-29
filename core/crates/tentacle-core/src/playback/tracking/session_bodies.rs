//! Les corps que le rapporteur poste à Jellyfin : `/Sessions/Playing` au
//! début, `/Sessions/Playing/Progress` au battement et après un saut.
//!
//! Portage à l'identique de ce que construit `usePlaybackReporting`
//! (`hooks/usePlayback.ts`, api-client). ⚠️ Champs d'API de Jellyfin : mêmes
//! noms, même ORDRE (celui du littéral d'origine), même présence — un
//! `PlaySessionId` inconnu est absent, jamais `null`. Les nombres s'écrivent
//! comme `JSON.stringify` (`js_json`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_json;
use super::reports::{TrackingPlayMethod, TrackingReporterState, safe_position_ticks};

/// Le battement : un `/Sessions/Playing/Progress` toutes les dix secondes.
pub const REPORT_INTERVAL_MS: f64 = 10_000.0;

/// Lecture directe, remux (image copiée, son converti), ou transcodage.
pub fn play_method(is_direct_play: bool, is_direct_stream: Option<bool>) -> TrackingPlayMethod {
    if is_direct_play {
        TrackingPlayMethod::DirectPlay
    } else if is_direct_stream.unwrap_or(false) {
        TrackingPlayMethod::DirectStream
    } else {
        TrackingPlayMethod::Transcode
    }
}

/// La position au début d'une lecture : celle qu'on donne si elle est
/// positive, sinon celle que le rapporteur tenait.
pub fn start_position(current_seconds: f64, initial_position_seconds: Option<f64>) -> f64 {
    match initial_position_seconds {
        Some(initial) if initial > 0.0 => initial,
        _ => current_seconds,
    }
}

/// Le corps de `/Sessions/Playing`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct TrackingStartBody {
    pub item_id: String,
    pub media_source_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub play_session_id: Option<String>,
    pub can_seek: bool,
    pub play_method: TrackingPlayMethod,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub audio_stream_index: f64,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub subtitle_stream_index: f64,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub position_ticks: f64,
    pub is_paused: bool,
}

/// Le corps de `/Sessions/Playing/Progress`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct TrackingProgressBody {
    pub item_id: String,
    pub media_source_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub play_session_id: Option<String>,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub position_ticks: f64,
    pub is_paused: bool,
    pub can_seek: bool,
    pub play_method: TrackingPlayMethod,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub audio_stream_index: f64,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub subtitle_stream_index: f64,
}

/// Le titre rapporté ; `None` sans titre (rien ne part).
fn item_of(refs: &TrackingReporterState) -> Option<&str> {
    refs.item_id.as_deref().filter(|id| !id.is_empty())
}

/// Le début d'une lecture : jamais en pause, à la position du rapporteur.
pub fn start_body(refs: &TrackingReporterState) -> Option<TrackingStartBody> {
    let item_id = item_of(refs)?;
    Some(TrackingStartBody {
        item_id: item_id.to_owned(),
        media_source_id: refs.media_source_id.clone().unwrap_or_else(|| item_id.to_owned()),
        play_session_id: refs.play_session_id.clone(),
        can_seek: true,
        play_method: refs.play_method,
        audio_stream_index: refs.audio_stream_index,
        subtitle_stream_index: refs.subtitle_stream_index.unwrap_or(-1.0),
        position_ticks: safe_position_ticks(refs.position),
        is_paused: false,
    })
}

/// Un battement, ou le rapport immédiat d'un saut.
pub fn progress_body(refs: &TrackingReporterState) -> Option<TrackingProgressBody> {
    let item_id = item_of(refs)?;
    Some(TrackingProgressBody {
        item_id: item_id.to_owned(),
        media_source_id: refs.media_source_id.clone().unwrap_or_else(|| item_id.to_owned()),
        play_session_id: refs.play_session_id.clone(),
        position_ticks: safe_position_ticks(refs.position),
        is_paused: refs.paused,
        can_seek: true,
        play_method: refs.play_method,
        audio_stream_index: refs.audio_stream_index,
        subtitle_stream_index: refs.subtitle_stream_index.unwrap_or(-1.0),
    })
}

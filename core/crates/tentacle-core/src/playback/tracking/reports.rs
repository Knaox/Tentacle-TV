//! Les RAPPORTS de lecture — leurs parts pures : l'état d'une lecture, ce qui
//! fait un bord (pause, reprise, saut), ce que note la file persistée.
//!
//! Portage à l'identique de `hooks/playbackChannelReport.ts` et de
//! `safePositionTicks` (`hooks/playbackTransport.ts`, api-client). Par le canal
//! de session, un rapport est un message sur le socket déjà ouvert ; sans
//! canal, HTTP. Ce que le TypeScript lisait dans des `ref` React est ici une
//! `struct` (`TrackingReporterState`) ; l'heure est un paramètre. L'envoi
//! lui-même (canal, HTTP, file) reste à l'hôte : ces règles disent QUOI.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_json;
use super::stop_projection::TICKS_PER_SECOND;

/// Au-delà de cet écart avec la position attendue, un report de position est un saut.
pub const SEEK_JUMP_SECONDS: f64 = 2.5;

/// Méthode de lecture, au sens de Jellyfin (`PlayMethod`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum TrackingPlayMethod {
    DirectPlay,
    DirectStream,
    Transcode,
}

/// Pourquoi un rapport part. Un BORD (pause, reprise, saut, pistes, volume)
/// vaut une requête à Jellyfin ; un battement (`tick`) ne fait que tenir la
/// position du backend à jour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum TrackingPlaybackEvent {
    Tick,
    Pause,
    Unpause,
    Seek,
    Tracks,
    Volume,
}

/// L'état d'une lecture, tel que le lecteur le connaît à l'instant de l'envoi
/// (`PlaybackStateDto`). ⚠️ Ces noms traversent le canal de session ET le
/// stockage de l'appareil (file des rapports) : ils ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingPlaybackState {
    pub item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub media_source_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub play_session_id: Option<String>,
    pub play_method: TrackingPlayMethod,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub position_ticks: f64,
    pub is_paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "js_json::optional_number")]
    #[ts(optional, type = "number")]
    pub audio_stream_index: Option<f64>,
    /// -1 = aucun sous-titre.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "js_json::optional_number")]
    #[ts(optional, type = "number")]
    pub subtitle_stream_index: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub can_seek: Option<bool>,
    /// 0 à 100.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "js_json::optional_number")]
    #[ts(optional, type = "number")]
    pub volume_level: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_muted: Option<bool>,
}

/// Ce que le rapporteur tient d'une lecture (les `ref` du TypeScript).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingReporterState {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub item_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub media_source_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub play_session_id: Option<String>,
    pub play_method: TrackingPlayMethod,
    pub audio_stream_index: f64,
    /// `null` : aucun sous-titre.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subtitle_stream_index: Option<f64>,
    /// La position du lecteur, en secondes.
    pub position: f64,
    pub paused: bool,
}

/// Des secondes aux ticks de Jellyfin ; NaN, l'infini et le négatif valent 0.
pub fn safe_position_ticks(seconds: f64) -> f64 {
    let ticks = (seconds * TICKS_PER_SECOND).floor();
    if ticks.is_finite() && ticks >= 0.0 { ticks } else { 0.0 }
}

/// L'état courant d'une lecture ; `None` sans titre.
pub fn state_from_refs(refs: &TrackingReporterState) -> Option<TrackingPlaybackState> {
    let item_id = refs.item_id.as_deref().filter(|id| !id.is_empty())?;
    Some(TrackingPlaybackState {
        item_id: item_id.to_owned(),
        // `??` : une source vide reste vide.
        media_source_id: Some(refs.media_source_id.clone().unwrap_or_else(|| item_id.to_owned())),
        play_session_id: refs.play_session_id.clone(),
        play_method: refs.play_method,
        position_ticks: safe_position_ticks(refs.position),
        is_paused: refs.paused,
        audio_stream_index: Some(refs.audio_stream_index),
        subtitle_stream_index: Some(refs.subtitle_stream_index.unwrap_or(-1.0)),
        can_seek: Some(true),
        volume_level: None,
        is_muted: None,
    })
}

/// Ce qu'un bord porte sur le canal de session (`playback:progress`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackingChannelEdge {
    pub event: TrackingPlaybackEvent,
    pub state: TrackingPlaybackState,
}

/// Un bord par le canal : ce qu'il faut y envoyer, `None` sans titre. Que le
/// canal porte ou non la télémétrie, c'est l'hôte qui le sait.
pub fn channel_edge(refs: &TrackingReporterState, event: TrackingPlaybackEvent) -> Option<TrackingChannelEdge> {
    state_from_refs(refs).map(|state| TrackingChannelEdge { event, state })
}

/// Le corps d'un `/Sessions/Playing/Stopped`. ⚠️ Champs de Jellyfin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct TrackingStoppedBody {
    pub item_id: String,
    pub media_source_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub play_session_id: Option<String>,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub position_ticks: f64,
}

pub fn stopped_body(state: &TrackingPlaybackState) -> TrackingStoppedBody {
    TrackingStoppedBody {
        item_id: state.item_id.clone(),
        media_source_id: state.media_source_id.clone().unwrap_or_else(|| state.item_id.clone()),
        play_session_id: state.play_session_id.clone(),
        position_ticks: state.position_ticks,
    }
}

/// Un saut se lit dans l'écart entre la position reçue et celle attendue : le
/// lecteur de bureau n'appelle pas `reportSeek`, il ne donne que sa position.
pub fn is_seek_jump(previous_seconds: f64, previous_at: f64, was_paused: bool, seconds: f64, now_ms: f64) -> bool {
    let expected = if was_paused {
        previous_seconds
    } else {
        previous_seconds + (now_ms - previous_at) / 1000.0
    };
    (seconds - expected).abs() > SEEK_JUMP_SECONDS
}

/// Ce qu'une nouvelle position demande à l'hôte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackingPositionUpdate {
    /// Pause, reprise ou saut : un BORD, à porter aussitôt sur le canal s'il
    /// porte la télémétrie (`channel_edge`). `null` : un battement ordinaire.
    pub edge: Option<TrackingPlaybackEvent>,
    /// La position à noter dans la file persistée (`live`) — tout de suite à
    /// un bord, sinon au fil de l'eau. `null` : rien à noter.
    pub live: Option<TrackingPlaybackState>,
}

/// Nouvelle position du lecteur. Par le canal, pause, reprise et saut sont
/// des BORDS : le backend les relaie aussitôt à Jellyfin. Sans canal, le
/// prochain battement les porte. Avant le début (`started` faux), la position
/// est tenue et rien ne part.
pub fn apply_position(
    refs: &mut TrackingReporterState,
    last_update_at: &mut f64,
    started: bool,
    seconds: f64,
    is_paused: bool,
    now_ms: f64,
) -> TrackingPositionUpdate {
    let was_paused = refs.paused;
    let previous_seconds = refs.position;
    let previous_at = *last_update_at;
    refs.position = seconds;
    refs.paused = is_paused;
    *last_update_at = now_ms;
    if !started {
        return TrackingPositionUpdate { edge: None, live: None };
    }
    let edge = if is_paused != was_paused {
        Some(if is_paused {
            TrackingPlaybackEvent::Pause
        } else {
            TrackingPlaybackEvent::Unpause
        })
    } else if previous_at > 0.0 && is_seek_jump(previous_seconds, previous_at, was_paused, seconds, now_ms) {
        Some(TrackingPlaybackEvent::Seek)
    } else {
        None
    };
    TrackingPositionUpdate {
        edge,
        live: state_from_refs(refs),
    }
}

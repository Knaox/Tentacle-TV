//! Les droits du compte, les clés de titre et les sessions déclarées, tels
//! qu'ils traversent la porte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::Unknown;
use crate::octave::declared::{DeclaredPlayback, LastDeclared, declared_playback_of, should_redeclare};
use crate::octave::keys::{ParsedTrackKey, normalize_mbid, parse_track_key};
use crate::octave::rights::{MusicRights, read_music_rights};
use crate::octave::track::TrackRef;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicRightsTold {
    /// La réponse validée ; `null` : elle n'a pas la forme.
    pub rights: Option<MusicRights>,
    /// Ce qui s'applique : la réponse, sinon le comportement d'avant.
    pub effective: MusicRights,
}

pub fn music_rights(raw: &Value) -> MusicRightsTold {
    let rights = read_music_rights(raw);
    MusicRightsTold {
        effective: rights.clone().unwrap_or_else(MusicRights::before),
        rights,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct TrackKeyTold {
    /// `null` : une clé mal formée.
    pub parsed: Option<ParsedTrackKey>,
    /// La valeur lue comme un MBID, normalisé ; `null` : ce n'en est pas un.
    pub mbid: Option<String>,
}

pub fn track_key(value: &Value) -> TrackKeyTold {
    TrackKeyTold {
        parsed: value.as_str().and_then(parse_track_key),
        mbid: normalize_mbid(value),
    }
}

/// L'état du lecteur à déclarer aux sessions en cours (`sessions.musicControl`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct DeclaredAsk {
    #[ts(type = "Record<string, unknown> | null")]
    pub track: Option<TrackRef>,
    /// La phase du lecteur (« idle », « starting », « playing »…).
    pub phase: String,
    pub position_ms: f64,
    /// La durée que la barre montre (`PositionState.durationMs`).
    #[serde(default)]
    #[ts(optional, type = "number | null")]
    pub position_duration_ms: Option<Unknown>,
    /// La durée de l'instantané (`PlayerSnapshot.durationMs`).
    #[serde(default)]
    #[ts(optional, type = "number | null")]
    pub duration_ms: Option<Unknown>,
    /// Ce qui a été déclaré en dernier, et quand.
    #[serde(default)]
    #[ts(optional)]
    pub last: Option<LastDeclared>,
    pub now: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct DeclaredTold {
    /// `null` : rien ne joue.
    pub state: Option<DeclaredPlayback>,
    /// Faut-il le redire maintenant ?
    pub redeclare: bool,
}

pub fn declared(ask: &DeclaredAsk) -> DeclaredTold {
    let state = declared_playback_of(
        ask.track.as_deref(),
        &ask.phase,
        ask.position_ms,
        ask.position_duration_ms.as_ref(),
        ask.duration_ms.as_ref(),
    );
    DeclaredTold {
        redeclare: should_redeclare(ask.last.as_ref(), state.as_ref(), ask.now),
        state,
    }
}

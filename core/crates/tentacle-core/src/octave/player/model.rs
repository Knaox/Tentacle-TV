//! Ce que l'interface lit du lecteur (`playerState.ts`) et ce que le moteur
//! audio de l'hôte échange avec le cœur (`musicPlayback.ts`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::listening::MusicScope;
use crate::octave::track::TrackRef;
use crate::sound::SoundFact;

/// L'instantané du lecteur : titre, état, volume. La FILE se lit à part
/// (`liveQueue`), la position aussi : elle change plusieurs fois par seconde.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlayerSnapshot")]
pub struct PlayerSnapshot {
    #[ts(type = "Record<string, unknown> | null")]
    pub current: Option<TrackRef>,
    /// L'intention de l'utilisateur : le bouton Lecture/Pause la reflète AU CLIC.
    pub wants_play: bool,
    /// « idle », « starting », « playing », « paused », « stalled », « ended », « error ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: crate::wire::FixedStr,
    #[ts(type = "number | null")]
    pub duration_ms: Option<Value>,
    pub volume: f64,
    pub muted: bool,
    /// Le format réellement décodé si le moteur l'a dit, sinon celui du titre.
    #[ts(type = "Record<string, unknown> | null")]
    pub format: Option<Value>,
    /// « library » ou « plugin ».
    pub origin: Option<String>,
    /// La source en cours est la copie GARDÉE sur cet appareil.
    pub from_device: bool,
    /// « noSource » ou « engine ».
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub error: Option<crate::wire::FixedStr>,
    /// « retrySoon » : « Lecture dans un instant… ».
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub notice: Option<crate::wire::FixedStr>,
}

impl Default for PlayerSnapshot {
    fn default() -> Self {
        Self {
            current: None,
            wants_play: false,
            phase: "idle",
            duration_ms: None,
            volume: 1.0,
            muted: false,
            format: None,
            origin: None,
            from_device: false,
            error: None,
            notice: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePositionState")]
pub struct PositionState {
    pub position_ms: f64,
    #[ts(type = "number | null")]
    pub duration_ms: Option<Value>,
    /// Le son avance : la barre peut glisser entre deux nouvelles du moteur.
    pub running: bool,
}

/// La phase affichée d'après l'état du moteur (une attente au démarrage reste « starting »).
pub fn engine_phase(status: &str, current: &'static str) -> &'static str {
    match status {
        "playing" => "playing",
        "paused" => "paused",
        "error" => "error",
        "ended" => "ended",
        "buffering" if current == "starting" => "starting",
        "buffering" => "stalled",
        _ => current,
    }
}

/// Ce que le moteur dit de lui (`EngineState`), réduit à ce que le lecteur lit.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveEngineState")]
pub struct EngineState {
    /// « idle », « loading », « playing », « paused », « buffering », « ended », « error ».
    pub status: String,
    pub track_key: Option<String>,
    pub position_ms: f64,
    #[ts(type = "number | null")]
    pub duration_ms: Option<Value>,
    pub volume: Option<f64>,
    pub muted: Option<bool>,
    #[ts(type = "Record<string, unknown> | null")]
    pub format: Option<Value>,
}

/// Ce que le moteur de l'hôte rapporte au cœur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEngineEvent")]
pub enum EngineEvent {
    State {
        state: EngineState,
    },
    /// Enchaînement sans blanc fait par le moteur.
    Advanced {
        #[serde(default)]
        from_key: Option<String>,
        to_key: Option<String>,
        /// Où le titre d'avant s'est tu, et sa durée, vus du lecteur : dits par le téléphone, sauf après un fondu (qui le quitte
        /// avant sa fin par nature).
        #[serde(default)]
        from_ms: Option<f64>,
        #[serde(default)]
        from_duration_ms: Option<f64>,
    },
    /// Le moteur a besoin d'une source fraîche pour ce titre ; du téléphone : le suivant préparé ne s'ouvre pas.
    NeedSource {
        track_key: String,
    },
    Swapped {
        track_key: String,
        origin: String,
    },
    /// Les contrôles du système (écran verrouillé, casque) : « play », « pause », « next », « previous », « stop ».
    Remote {
        command: String,
    },
    /// Le système a coupé le son (il est déjà en pause), ou le rend (`crate::sound`).
    Sound {
        heard: SoundFact,
    },
    /// La barre de l'écran verrouillé, d'une montre : aller là dans le titre.
    SeekTo {
        position_ms: f64,
    },
    /// L'hôte s'attache : `absoluteSources`, il veut des sources ABSOLUES avec
    /// leurs en-têtes (un moteur sans relais : `host_sources.rs`).
    Attach {
        #[serde(default)]
        absolute_sources: bool,
        /// À quoi tient la musique ici (`octave/listening`) ; absent : au mode Octave.
        #[serde(default)]
        scope: MusicScope,
    },
    /// L'application est fermée pour de bon (balayée) et son processus survit (Android) : la musique s'arrête, et
    /// aucune écoute quittée ne reviendra.
    AppClosed,
}

/// Un ordre du cœur au moteur de l'hôte (`AudioEnginePort`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "command", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEngineCommand")]
pub enum EngineCommand {
    Play {
        #[ts(type = "Record<string, unknown>")]
        track: TrackRef,
        /// La source de lecture (`PlaybackSource`).
        #[ts(type = "Record<string, unknown>")]
        source: Value,
        start_ms: f64,
    },
    /// Le suivant à précharger ; `null` : plus rien après.
    SetNext {
        #[ts(type = "Record<string, unknown> | null")]
        track: Option<TrackRef>,
        #[ts(type = "Record<string, unknown> | null")]
        source: Option<Value>,
        /// La « transition douce » vers ce suivant (ms), déjà décidée ici (`pages/crossfade.rs`) pour un
        /// moteur qui ne la décide pas lui-même ; absente : enchaînement ordinaire, sans blanc.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        crossfade_ms: Option<f64>,
    },
    Pause,
    /// Une vidéo part : l'hôte rend l'écran verrouillé et les touches média, qu'il reprend au premier `play` ou
    /// `resume`. Jamais donné au bureau (`octave/listening`).
    HandOver,
    Resume,
    Stop,
    Seek {
        position_ms: f64,
        /// Le titre où l'on va, pour le téléphone : pendant un fondu, c'est lui qui reste seul, le sortant comme l'entrant.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        track_key: Option<String>,
    },
    SetVolume {
        volume: f64,
        /// Le même, en gain linéaire (la courbe de l'oreille : le cube, celle de mpv), prêt à multiplier ; pour le téléphone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        gain: Option<f64>,
    },
    SetMuted {
        muted: bool,
    },
    /// Le téléphone s'est attaché : le rythme de ses rapports et sa réserve (`phone_limits.rs`). Avant tout autre ordre.
    Configure {
        state_every_ms: f64,
        state_behind_every_ms: f64,
        ahead_low_ms: f64,
        ahead_high_ms: f64,
        ahead_bytes: f64,
        network_timeout_ms: f64,
    },
    /// Une source fraîche pour un titre que le moteur tient déjà.
    SwapSource {
        track_key: String,
        #[ts(type = "Record<string, unknown>")]
        source: Value,
    },
}

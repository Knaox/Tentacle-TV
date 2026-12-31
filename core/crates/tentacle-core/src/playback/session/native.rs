//! LE LECTEUR TENU EN NATIF : ce qu'il reçoit, ce qu'il dit. Un téléphone endort le JavaScript de son app ; mpv et une télé,
//! eux, continuent. Leurs ordres et leurs nouvelles passent donc du moteur au code natif et retour, sans l'app — comme la
//! musique (`octave::player::engine`). L'écran n'apprend que ce qu'il montre (`PlayerMotion`).
//!
//! Le natif ne traduit rien : il redonne ce que mpv ou la télé disent, dans leurs mots, et `port` en tire les faits de la
//! séance. Une seule règle pour l'iPhone et pour Android.
//!
//! ```text
//! évènement `player` ─▶ open · paused · seek · audio · subtitle… (le natif exécute)
//! playerNews ◀─ attach, puis ce que dit le lecteur ; `remote` : écran verrouillé, casque, petite fenêtre
//! ```

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::order::{PlayerEngine, PlayerSubtitleFile};
use crate::sound::SoundFact;

/// Une option de mpv, posée avant qu'il naisse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerCoreOption {
    pub name: String,
    pub value: String,
}

/// Le pas des sauts que le système propose hors de l'écran : écran verrouillé, petite fenêtre (secondes).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerSteps {
    pub back: f64,
    pub forward: f64,
}

/// Un flux à ouvrir, prêt pour le lecteur. Les temps sont les SIENS, en secondes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerNativeStream {
    /// À redonner avec tout ce que le lecteur en dit (`PlayerLoad.load`).
    pub load: u32,
    /// ⚠️ Porte le jeton : jamais journalisée.
    pub url: String,
    pub start_seconds: f64,
    /// S'ouvrir en pause.
    pub paused: bool,
    pub rate: f64,
    /// Les pistes, par l'identifiant de mpv ; `null` : la sienne (voix), aucune (sous-titre).
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
    /// Un sous-titre à part, à ajouter et à montrer.
    pub subtitle_file: Option<PlayerSubtitleFile>,
    pub reserve_seconds: Option<f64>,
    pub seek_backoff_seconds: f64,
    pub duration_seconds: Option<f64>,
    pub title: String,
    pub subtitle_line: Option<String>,
    pub poster_url: Option<String>,
    /// Diffusion : ce que l'adresse sert.
    pub content_type: Option<String>,
    pub steps: PlayerSteps,
    /// mpv : ses réserves, ses délais, ses reprises. Le natif y ajoute ce qui tient à la plateforme (image, son, polices).
    pub options: Vec<PlayerCoreOption>,
}

/// Un ordre au lecteur natif.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerNativeOrder {
    /// Ouvrir ce flux ; il remplace celui d'avant.
    Open {
        stream: Box<PlayerNativeStream>,
    },
    Paused {
        paused: bool,
    },
    Seek {
        seconds: f64,
    },
    Audio {
        id: f64,
    },
    /// `null` : aucun.
    Subtitle {
        id: Option<f64>,
    },
    AddSubtitle {
        url: String,
    },
    Rate {
        rate: f64,
    },
    /// Un champ `null` ne change rien.
    Tune {
        reserve_seconds: Option<f64>,
        seek_backoff_seconds: Option<f64>,
    },
    /// Le flux s'est-il perdu sans erreur ? Il répond `checked`.
    CheckStream,
    /// L'écran du téléphone reste allumé, ou suit son délai.
    Awake {
        on: bool,
    },
}

/// Une piste, telle que mpv la liste (`track-list`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerNativeTrack {
    pub id: f64,
    /// `video`, `audio`, `sub`.
    #[serde(rename = "type")]
    pub sort: String,
    pub external: bool,
    #[ts(optional = nullable)]
    pub external_filename: Option<String>,
    #[ts(optional = nullable)]
    pub title: Option<String>,
    #[ts(optional = nullable)]
    pub lang: Option<String>,
    #[ts(optional = nullable)]
    pub codec: Option<String>,
    pub selected: bool,
    pub default: bool,
    pub forced: bool,
}

/// Un geste venu d'ailleurs que de l'écran : écran verrouillé, casque, petite fenêtre, montre.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerRemote {
    Play,
    Pause,
    Toggle,
    /// Un saut du pas commun (`PlayerSteps`).
    Back,
    Forward,
    /// Un saut dont le système a choisi la longueur.
    By {
        seconds: f64,
    },
    /// Aller à cet instant, au temps du lecteur.
    To {
        seconds: f64,
    },
}

/// Où en est la télé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerTvState {
    #[default]
    Idle,
    Loading,
    Buffering,
    Playing,
    Paused,
}

/// Pourquoi la télé ne joue plus rien.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerTvIdle {
    Finished,
    Cancelled,
    Interrupted,
    Error,
}

/// Ce que dit le lecteur natif. `load` : l'ouverture dont il parle ; un écho d'une autre s'écarte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerNativeNews {
    /// Il est là : il prend le flux en cours, puis les ordres qui l'attendaient.
    Attach {
        engine: PlayerEngine,
    },
    Detach {
        engine: PlayerEngine,
    },
    /// mpv a ouvert le fichier.
    Loaded {
        load: u32,
        duration: f64,
        width: f64,
        tracks: Vec<PlayerNativeTrack>,
    },
    Tracks {
        load: u32,
        tracks: Vec<PlayerNativeTrack>,
    },
    Progress {
        load: u32,
        position: f64,
        duration: f64,
        cache_seconds: f64,
        input_bps: f64,
    },
    /// L'image est là : la première, ou celle d'un saut.
    Restart {
        load: u32,
        position: f64,
    },
    Buffering {
        load: u32,
        buffering: bool,
    },
    /// Il s'est arrêté, ou a repris : l'écho d'un ordre, ou de lui-même.
    Paused {
        paused: bool,
    },
    Ended {
        load: u32,
    },
    /// `code` : `mpv_error` (0 : le lecteur lui-même n'a pas pu naître) ; `message` : ce que mpv en écrit, faute de code.
    Failed {
        load: u32,
        #[serde(default)]
        #[ts(optional = nullable)]
        code: Option<f64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        message: Option<String>,
    },
    Checked {
        load: u32,
        #[serde(default)]
        #[ts(optional = nullable)]
        ended: Option<bool>,
        #[serde(default)]
        #[ts(optional = nullable)]
        until_seconds: Option<f64>,
    },
    Remote {
        command: PlayerRemote,
    },
    /// Ce que le système fait au son (un appel, une autre app, un casque retiré). Le lecteur s'est déjà tu. Dit aussi par
    /// l'app pour le lecteur du système, qu'elle mène.
    Sound {
        fact: SoundFact,
    },
    /// L'app est à l'écran, ou derrière : derrière, rien ne se dessine.
    Shown {
        shown: bool,
    },
    /// La télé. `content_id` : l'adresse qu'elle lit.
    Tv {
        load: u32,
        state: PlayerTvState,
        #[serde(default)]
        #[ts(optional = nullable)]
        idle: Option<PlayerTvIdle>,
        position: f64,
        duration: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        content_id: Option<String>,
    },
}

/// Ce que l'écran montre d'un lecteur natif : un bord aussitôt, la position à mesure. Les temps sont ceux du FILM.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerMotion {
    /// L'ouverture en cours a montré son image.
    pub started: bool,
    pub paused: bool,
    pub buffering: bool,
    pub ended: bool,
    /// Il avance : la barre prolonge d'elle-même entre deux nouvelles.
    pub running: bool,
    pub position_seconds: f64,
    pub buffered_seconds: f64,
}

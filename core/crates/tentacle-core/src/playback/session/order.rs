//! LES ORDRES : ce que le lecteur REÇOIT. Il les exécute dans l'ordre et ne décide rien ; ce qu'il ne sait pas faire
//! (une option de mpv sur le lecteur du système), il l'ignore.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qui lit ce flux.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerEngine {
    /// libmpv.
    #[default]
    Mpv,
    /// Le lecteur du système (AVPlayer, ExoPlayer).
    System,
    /// Une télé (Google Cast) : l'app lui passe l'adresse, et raconte ce qu'elle fait.
    Cast,
}

/// Ce que l'adresse sert.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerStreamKind {
    /// Une liste HLS : conversion ou remux de Jellyfin.
    Hls,
    /// Le fichier lui-même, lu par plages.
    File,
    /// Un titre gardé sur l'appareil : un chemin, jamais une adresse.
    Kept,
}

/// La piste audio à prendre, désignée de trois façons : chaque lecteur emploie celle qu'il comprend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerAudioPick {
    /// L'index du flux chez Jellyfin ; `null` pour un titre gardé.
    pub index: Option<f64>,
    /// L'identifiant du lecteur (`aid` de mpv, ou l'identifiant qu'il a donné à la piste).
    pub id: Option<String>,
    /// Le rang parmi les pistes audio, à partir de 0 (lecteur du système).
    pub position: Option<u32>,
}

/// Le sous-titre à montrer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerSubtitle {
    #[default]
    Off,
    /// Une piste du fichier, par l'identifiant du lecteur.
    Track { id: String },
    /// Un fichier à part, par sa clé (`files` du flux) : ajouté au lecteur, ou dessiné par l'app.
    File { key: String },
}

/// Un sous-titre hors du flux.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerSubtitleFile {
    pub key: String,
    /// Son adresse, ou son chemin pour un titre gardé. ⚠️ Elle porte le jeton : jamais journalisée.
    pub url: String,
    /// `ass`, `srt`, `vtt`…
    pub codec: String,
    pub language: Option<String>,
    pub label: String,
    pub forced: bool,
}

/// Ouvrir un flux. Il remplace celui d'avant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerLoad {
    /// Le numéro de cette ouverture, à redonner avec tout ce que le lecteur en dit : un écho de la précédente s'écarte.
    pub load: u32,
    pub engine: PlayerEngine,
    pub kind: PlayerStreamKind,
    /// ⚠️ Porte le jeton : jamais journalisée.
    pub url: String,
    /// Le même titre se rouvre : garder sa dernière image à l'écran.
    pub reopening: bool,
    /// Où commencer, au temps DU LECTEUR (secondes).
    pub start_seconds: f64,
    /// Ce que le moteur ajoute au temps du lecteur pour avoir celui du film ; le lecteur n'en fait rien.
    pub offset_seconds: f64,
    /// S'ouvrir en pause (une salle qui attend).
    pub start_paused: bool,
    pub audio: Option<PlayerAudioPick>,
    pub subtitle: PlayerSubtitle,
    pub files: Vec<PlayerSubtitleFile>,
    /// La durée du film, connue avant que le lecteur ne la lise.
    pub duration_seconds: Option<f64>,
    pub title: String,
    pub subtitle_line: Option<String>,
    pub poster_url: Option<String>,
    /// Le débit total de ce flux, en bits/s ; `null` : inconnu.
    pub bitrate: Option<f64>,
    /// Combien de secondes de film charger avant de partir ; `null` : au lecteur de voir (un fichier du disque).
    pub reserve_seconds: Option<f64>,
    /// mpv : le recul du démultiplexeur d'un saut exact (`hr-seek-demuxer-offset`), en secondes.
    pub seek_backoff_seconds: f64,
    /// Diffusion : ce que l'adresse sert (`application/x-mpegURL`, `video/mp4`…). La télé choisit son lecteur d'après lui.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub content_type: Option<String>,
}

/// Un ordre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerOrder {
    Load {
        load: Box<PlayerLoad>,
    },
    Audio {
        pick: PlayerAudioPick,
    },
    Subtitle {
        subtitle: PlayerSubtitle,
    },
    Play,
    Pause,
    /// Aller à cet instant (temps du lecteur), à l'image près.
    Seek {
        seconds: f64,
    },
    /// La vitesse de lecture : le rattrapage doux d'une salle (0,95 à 1,05), et le retour à 1.
    Rate {
        rate: f64,
    },
    /// Deux réglages en cours de lecture ; un champ `null` ne change rien.
    Tune {
        seek_backoff_seconds: Option<f64>,
        reserve_seconds: Option<f64>,
    },
    /// Jellyfin est revenu : le lecteur a-t-il perdu son flux ? Il répond par `streamChecked`.
    CheckStream,
}

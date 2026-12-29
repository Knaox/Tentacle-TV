//! QUI JOUE, ET QUOI : ce qu'une app dit en ouvrant une séance — le titre, le lecteur dont elle dispose, et ce que le
//! moteur ne peut pas savoir seul (les mots de sa langue pour nommer une piste, son nom pour les détails d'un échec).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::order::PlayerEngine;
use crate::playback::watch::WatchEpisode;

/// Ce que « Lire » ouvre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerTarget {
    pub item_id: String,
    /// La version choisie sur la fiche (`MediaSource.Id`) ; absente : celle que Jellyfin lirait.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub version: Option<String>,
    /// L'instant demandé, en secondes du film ; absent : la reprise du compte. Au-delà de la fin : oublié.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub start_seconds: Option<f64>,
    /// « Regarder en ligne » : le fichier gardé sur l'appareil est laissé de côté.
    #[serde(default)]
    pub from_server: bool,
}

/// Le système d'un téléphone ou d'une tablette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MobileSystem {
    Ios,
    Android,
}

/// Le lecteur dont l'app dispose : le profil d'appareil envoyé à Jellyfin en découle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerDevice {
    /// Le bureau : libmpv, qui lit tout.
    Desktop,
    /// Un téléphone, une tablette : le lecteur du système et le lecteur avancé (libmpv). Le moteur choisit lequel lit.
    Mobile {
        system: MobileSystem,
        /// Le lecteur avancé est dans cette app.
        mpv: bool,
        /// iOS : la puce décode l'AV1 (A17 Pro et plus).
        #[serde(default)]
        av1_hardware: bool,
        /// iOS : le son sort déjà sur un récepteur AirPlay.
        #[serde(default)]
        air_play: bool,
    },
}

/// Les mots qui nomment une piste d'un titre gardé, dans la langue de l'app.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerTrackWords {
    /// « Par défaut », « Forcé », « Externe ».
    pub default: String,
    pub forced: String,
    pub external: String,
    /// Une piste sans nom : « Piste {{index}} », où `{{index}}` est remplacé par son rang.
    pub fallback: String,
}

/// Comment l'app joue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerSetup {
    pub device: PlayerDevice,
    /// Le nom et la version de l'app, pour les détails d'un échec (« Tentacle desktop 1.60.0 »).
    pub app: String,
    /// La langue de l'app (« fr »).
    pub locale: String,
    #[serde(default)]
    pub words: PlayerTrackWords,
    /// Le lecteur sait dire s'il a perdu son flux SANS erreur (mpv : `demuxer-cache-state`) ; il est alors interrogé
    /// (`checkStream`) au retour de Jellyfin.
    #[serde(default)]
    pub checks_stream: bool,
    /// Les passages à sauter et la suite suivent les réglages de lecture du COMPTE ; faux : ceux d'office.
    #[serde(default)]
    pub account_passages: bool,
    /// Les lecteurs que l'app tient en NATIF : leurs ordres et leurs nouvelles vont droit au moteur (évènement `player`,
    /// intention `playerNews`), sans passer par elle.
    #[serde(default)]
    pub native: Vec<PlayerEngine>,
    /// Banc : aucun rapport de lecture ne part.
    #[serde(default)]
    pub hold_reports: bool,
}

/// Les voisins qui remplacent ceux de la série : une soirée, une file de titres.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerNeighbours {
    #[serde(default)]
    pub previous: Option<WatchEpisode>,
    #[serde(default)]
    pub next: Option<WatchEpisode>,
}

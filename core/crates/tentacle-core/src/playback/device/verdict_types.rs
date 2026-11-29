//! Les types du verdict de lecture de l'appareil (`devicePlaybackVerdict.ts`,
//! shared) : ce qu'on lui donne, ce qu'il rend. ⚠️ Les noms et les valeurs
//! traversent la porte : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::audio_cost::DeviceAudioSource;
use super::lite::LitePlaybackPolicy;
use super::media_profile::DeviceMediaProfile;
use super::video_support::DeviceVideoSource;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum DevicePlayMethod {
    DirectPlay,
    DirectStream,
    Transcode,
    Refuse,
}

/// Le chemin du son : tel quel vers l'ampli, décodé ici, converti par le serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DeviceAudioPath {
    Passthrough,
    Decoded,
    Converted,
    None,
}

/// Le chemin des sous-titres : rendus par le lecteur (`native`), livrés en
/// texte simple par le serveur (`text` : un ASS y perd ses styles), incrustés
/// dans l'image (`burnIn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DeviceSubtitlePath {
    Native,
    Text,
    BurnIn,
    None,
}

/// Ce qu'on dit au spectateur, discrètement (clés `player:deviceNotice.*`) :
/// la conversion de l'AV1.
pub const DEVICE_NOTICES: [&str; 1] = ["av1Converted"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DeviceNotice {
    Av1Converted,
}

/// Le sous-titre choisi (champs de Jellyfin, `MediaStream` de `types/media.ts`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct DeviceSubtitleSource {
    pub codec: Option<String>,
    pub is_external: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DevicePlaybackInput {
    pub profile: DeviceMediaProfile,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub video: Option<DeviceVideoSource>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub audio: Option<DeviceAudioSource>,
    /// Le sous-titre choisi ; absent : aucun.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subtitle: Option<DeviceSubtitleSource>,
    /// Le mode Lite (`lite_playback_policy`) : plafond de débit de la lecture
    /// directe, budget du son décodé. Absent : la règle d'avant, à l'identique
    /// (Shield, mode normal).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub lite: Option<LitePlaybackPolicy>,
    /// Débit de l'image (`BitRate` du flux vidéo), en b/s — lu par le plafond Lite.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub video_bitrate: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DevicePlaybackVerdict {
    pub method: DevicePlayMethod,
    /// Les raisons, avec les mots de Jellyfin (`TranscodeReasons`).
    pub reasons: Vec<String>,
    pub audio_path: DeviceAudioPath,
    pub subtitle_path: DeviceSubtitlePath,
    pub notice: Option<DeviceNotice>,
    /// La définition que le transcodage vise (sortie, décodeur) ; `null` : celle de la source.
    pub max_height: Option<f64>,
    /// Le débit que le transcodage vise (plafond Lite) ; `null` : celui du serveur.
    pub max_bitrate: Option<f64>,
}

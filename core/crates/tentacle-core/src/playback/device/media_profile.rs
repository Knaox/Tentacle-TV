//! Ce que CET appareil décode et sort — relevé sur l'appareil lui-même, jamais
//! supposé d'après une liste fixe.
//!
//! Portage à l'identique des types de `deviceMediaProfile.ts` (shared).
//! Android TV le lit dans `MediaCodecList` (décodeurs MATÉRIELS seulement :
//! `c2.android.*`, `c2.google.*` et `OMX.google.*` sont logiciels, qu'un
//! Cortex-A53 ne tient pas en vidéo), dans les capacités HDR de l'écran et
//! dans celles de la sortie HDMI. Le module natif rend exactement cette forme,
//! en JSON ; `parse_device_media_profile` la vérifie avant tout usage. Un banc
//! injecte à la place un profil SIMULÉ : même forme, `source: "simulated"`.
//!
//! Ce profil ne décide de rien : les moteurs en tirent leur déclaration
//! (`engines.rs`), la règle de lecture son verdict (`verdict.rs`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La version de la forme : un module natif plus ancien ou plus récent est ignoré.
pub const DEVICE_MEDIA_PROFILE_VERSION: f64 = 1.0;

/// Une définition testée sur le décodeur, et la cadence la plus haute qu'il y tient.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DecoderSizePoint {
    pub width: f64,
    pub height: f64,
    /// Cadence la plus haute tenue à cette définition (parmi 24, 25, 30, 48,
    /// 50, 60, 120), au sens de Media3. `0` : la définition n'est pas décodée.
    pub max_frame_rate: f64,
}

/// Un décodeur vidéo MATÉRIEL, pour un codec.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoDecoderCaps {
    /// Codec au sens de Jellyfin : `h264`, `hevc`, `vp9`, `av1`, `mpeg2video`, `vc1`, `mpeg4`, `vp8`.
    pub codec: String,
    /// Nom du décodeur (`OMX.brcm.video.h265.decoder`) — journaux et rapport.
    pub decoder: String,
    /// Profils décodés, avec les mots de Jellyfin (`High`, `Main 10`…). Vide :
    /// le décodeur ne les dit pas — aucun contrôle de profil alors.
    pub profiles: Vec<String>,
    /// Niveau le plus haut, dans l'unité du `Level` de Jellyfin. Relevé pour
    /// le rapport ; il ne DÉCIDE pas (cf. `video_support.rs`). `null` : inconnu.
    pub max_level: Option<f64>,
    /// Définition la plus grande que le décodeur annonce.
    pub max_width: f64,
    pub max_height: f64,
    /// Les définitions courantes (720p, 1080p, 2160p) et la cadence tenue à chacune.
    pub sizes: Vec<DecoderSizePoint>,
    /// Décode le 10 bits (HEVC Main 10, VP9 Profile 2, AV1 Main 10).
    pub ten_bit: bool,
    /// Le décodeur déclare le HDR10 — indicatif, le 10 bits suffit.
    pub hdr10: bool,
    /// Le décodeur déclare le HDR10+.
    pub hdr10_plus: bool,
}

/// Les plages HDR, côté écran (ce que la sortie HDMI annonce).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DisplayHdrTypes {
    pub hdr10: bool,
    pub hdr10_plus: bool,
    pub hlg: bool,
    pub dolby_vision: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceHdrCaps {
    /// `Display.getHdrCapabilities()` (ou les types du mode, Android 14+).
    pub display: DisplayHdrTypes,
    /// Profils Dolby Vision décodés (`video/dolby-vision`) : 4, 5, 7, 8, 9, 10.
    /// Vide : aucun décodeur Dolby Vision.
    pub dolby_vision_profiles: Vec<f64>,
}

/// Encodages que la sortie reçoit TELS QUELS (passthrough), au sens de
/// `AudioCapabilities` : ce que l'ampli ou le téléviseur décode lui-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum PassthroughEncoding {
    #[serde(rename = "ac3")]
    Ac3,
    #[serde(rename = "eac3")]
    Eac3,
    /// E-AC3 avec objets (Atmos).
    #[serde(rename = "eac3-joc")]
    Eac3Joc,
    #[serde(rename = "truehd")]
    Truehd,
    #[serde(rename = "dts")]
    Dts,
    #[serde(rename = "dtshd")]
    Dtshd,
}

impl PassthroughEncoding {
    /// Les six encodages, dans l'ordre de leur déclaration.
    pub const ALL: [Self; 6] = [
        Self::Ac3,
        Self::Eac3,
        Self::Eac3Joc,
        Self::Truehd,
        Self::Dts,
        Self::Dtshd,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ac3 => "ac3",
            Self::Eac3 => "eac3",
            Self::Eac3Joc => "eac3-joc",
            Self::Truehd => "truehd",
            Self::Dts => "dts",
            Self::Dtshd => "dtshd",
        }
    }

    /// L'encodage de ce nom exact (aucune casse pardonnée, comme le `Set` d'origine).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|encoding| encoding.as_str() == name)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceAudioCaps {
    pub passthrough: Vec<PassthroughEncoding>,
    /// Codecs que l'appareil DÉCODE lui-même (plateforme + extension FFmpeg du
    /// lecteur), au sens de Jellyfin. Un son décodé coûte du processeur
    /// (sensible sur un A53), mais se lit.
    pub decoded: Vec<String>,
    /// Canaux PCM que la sortie accepte (`AudioCapabilities.maxChannelCount`).
    pub max_pcm_channels: f64,
}

/// La sortie vidéo : le mode en cours, et le plus grand que l'écran propose.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceDisplayCaps {
    pub width: f64,
    pub height: f64,
    pub refresh_rate: f64,
    pub max_width: f64,
    pub max_height: f64,
}

/// `native` : lu sur l'appareil ; `simulated` : injecté par un banc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DeviceMediaProfileSource {
    Native,
    Simulated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceMediaProfile {
    pub version: f64,
    pub source: DeviceMediaProfileSource,
    /// Nom lisible : modèle et puce (`SHIELD Android TV · tegra`), ou le profil simulé (`BCM7271`).
    pub name: String,
    /// Version d'Android (API), pour le rapport.
    pub sdk: f64,
    /// Un décodeur matériel par codec (le meilleur quand il y en a plusieurs).
    pub video: Vec<VideoDecoderCaps>,
    pub hdr: DeviceHdrCaps,
    pub audio: DeviceAudioCaps,
    pub display: DeviceDisplayCaps,
}

/// Le décodeur matériel de ce codec, s'il y en a un.
pub fn hardware_decoder<'a>(profile: &'a DeviceMediaProfile, codec: &str) -> Option<&'a VideoDecoderCaps> {
    let wanted = codec.to_lowercase();
    profile.video.iter().find(|decoder| decoder.codec == wanted)
}

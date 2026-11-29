//! Ce qu'un MOTEUR de lecture sait lire — la seule chose qu'un client déclare.
//!
//! Portage à l'identique de `engineCapabilities.ts` (shared). Tout le reste
//! se décide dans `plan/` : codec de sortie d'un transcodage, copie du son,
//! plages HDR gardées, budget. Les moteurs partagés (mpv, AVPlayer, ExoPlayer,
//! le repli sûr) ont leur déclaration ici ; un moteur qui dépend de l'appareil
//! part de la sienne et y pose ce que l'appareil a répondu (`with_hdr`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les plages HDR qu'un moteur sait afficher. Le SDR va de soi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HdrSupport {
    pub hdr10: bool,
    /// HDR10+ : métadonnées dynamiques par-dessus le HDR10.
    pub hdr10_plus: bool,
    pub hlg: bool,
    /// Dolby Vision à couche unique (profils 5, 8.x, 10).
    pub dolby_vision: bool,
    /// Dolby Vision à couche d'amélioration (profil 7, disques UHD) : mpv en
    /// lit la base avec son RPU, AVPlayer et les téléviseurs LG non.
    pub dolby_vision_enhancement_layer: bool,
}

/// Ce que l'appareil a déclaré de ses plages HDR : seuls les champs présents
/// remplacent ceux du moteur (`Partial<HdrSupport>`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct HdrOverride {
    pub hdr10: Option<bool>,
    pub hdr10_plus: Option<bool>,
    pub hlg: Option<bool>,
    pub dolby_vision: Option<bool>,
    pub dolby_vision_enhancement_layer: Option<bool>,
}

/// Conteneur des segments HLS que le moteur lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SegmentContainer {
    Ts,
    Mp4,
}

impl SegmentContainer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ts => "ts",
            Self::Mp4 => "mp4",
        }
    }
}

/// Un moteur et ce qu'il décode. ⚠️ Les noms traversent la porte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EngineCapabilities {
    /// Nom du moteur, pour les journaux et les tests.
    pub engine: String,
    /// Codecs vidéo décodés, dans l'ORDRE de préférence pour la sortie d'un
    /// transcodage : le premier que le serveur a le droit d'encoder sert.
    pub video_codecs: Vec<String>,
    pub hdr: HdrSupport,
    /// Codecs audio décodés (au sens de Jellyfin : `dts`, `truehd`, `eac3`…).
    pub audio_codecs: Vec<String>,
    /// Canaux audio au plus.
    pub max_audio_channels: f64,
    /// Le codec de SORTIE quand le serveur convertit le son ; absent : l'AAC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub audio_output: Option<String>,
    pub segment_container: SegmentContainer,
}

const ALL_HDR: HdrSupport = HdrSupport {
    hdr10: true,
    hdr10_plus: true,
    hlg: true,
    dolby_vision: true,
    dolby_vision_enhancement_layer: true,
};

const NO_HDR: HdrSupport = HdrSupport {
    hdr10: false,
    hdr10_plus: false,
    hlg: false,
    dolby_vision: false,
    dolby_vision_enhancement_layer: false,
};

fn engine(
    name: &str,
    video_codecs: &[&str],
    hdr: HdrSupport,
    audio_codecs: &[&str],
    max_audio_channels: f64,
    segment_container: SegmentContainer,
) -> EngineCapabilities {
    EngineCapabilities {
        engine: name.to_owned(),
        video_codecs: video_codecs.iter().map(|codec| (*codec).to_owned()).collect(),
        hdr,
        audio_codecs: audio_codecs.iter().map(|codec| (*codec).to_owned()).collect(),
        max_audio_channels,
        audio_output: None,
        segment_container,
    }
}

/// mpv (bureau, mobile, Android TV) : ce que ffmpeg décode, donc tout — Dolby
/// Vision compris, et le transport TS sans restriction de codec audio.
pub fn mpv_engine() -> EngineCapabilities {
    engine(
        "mpv",
        &["hevc", "h264", "av1", "vp9"],
        ALL_HDR,
        &[
            "aac",
            "ac3",
            "eac3",
            "dts",
            "truehd",
            "flac",
            "opus",
            "mp3",
            "mp2",
            "vorbis",
            "alac",
            "pcm_s16le",
            "pcm_s24le",
        ],
        8.0,
        SegmentContainer::Ts,
    )
}

/// AVPlayer (Apple TV, iPhone, iPad) : le HEVC n'y passe en HLS qu'en fMP4.
/// Ni DTS ni TrueHD ; le Dolby Vision dépend de la box (`with_hdr`).
pub fn avplayer_engine() -> EngineCapabilities {
    let hdr = HdrSupport {
        hdr10: true,
        hdr10_plus: true,
        hlg: true,
        ..NO_HDR
    };
    engine(
        "avplayer",
        &["hevc", "h264"],
        hdr,
        &["aac", "ac3", "eac3", "flac", "alac", "mp3"],
        6.0,
        SegmentContainer::Mp4,
    )
}

/// ExoPlayer (Android TV, Android mobile) : HEVC et HDR10/HLG ; le Dolby
/// Vision et le DTS dépendent du modèle, on ne les promet pas.
pub fn exoplayer_engine() -> EngineCapabilities {
    let hdr = HdrSupport {
        hdr10: true,
        hlg: true,
        ..NO_HDR
    };
    engine(
        "exoplayer",
        &["hevc", "h264"],
        hdr,
        &["aac", "ac3", "eac3", "mp3", "opus", "flac"],
        6.0,
        SegmentContainer::Ts,
    )
}

/// Le repli après une erreur de lecture : H.264 SDR et AAC, que tout moteur
/// lit — on ne réessaie pas une copie qui vient peut-être d'échouer.
pub fn safe_fallback_engine() -> EngineCapabilities {
    engine("safe", &["h264"], NO_HDR, &["aac"], 6.0, SegmentContainer::Ts)
}

/// Un moteur partagé d'après son nom (`mpv`, `avplayer`, `exoplayer`, `safe`).
pub fn shared_engine(name: &str) -> Option<EngineCapabilities> {
    match name {
        "mpv" => Some(mpv_engine()),
        "avplayer" => Some(avplayer_engine()),
        "exoplayer" => Some(exoplayer_engine()),
        "safe" => Some(safe_fallback_engine()),
        _ => None,
    }
}

/// Le moteur, avec les plages HDR que l'appareil a déclarées.
pub fn with_hdr(engine: &EngineCapabilities, hdr: HdrOverride) -> EngineCapabilities {
    let base = engine.hdr;
    EngineCapabilities {
        hdr: HdrSupport {
            hdr10: hdr.hdr10.unwrap_or(base.hdr10),
            hdr10_plus: hdr.hdr10_plus.unwrap_or(base.hdr10_plus),
            hlg: hdr.hlg.unwrap_or(base.hlg),
            dolby_vision: hdr.dolby_vision.unwrap_or(base.dolby_vision),
            dolby_vision_enhancement_layer: hdr
                .dolby_vision_enhancement_layer
                .unwrap_or(base.dolby_vision_enhancement_layer),
        },
        ..engine.clone()
    }
}

/// Les `VideoRangeType` de Jellyfin qu'un moteur lit, pour un codec qui porte
/// le HDR (HEVC, AV1). Le H.264 n'existe qu'en SDR.
pub fn readable_range_types(hdr: HdrSupport) -> Vec<&'static str> {
    let mut ranges = vec!["SDR"];
    if hdr.hdr10 {
        ranges.push("HDR10");
    }
    if hdr.hdr10_plus {
        ranges.push("HDR10Plus");
    }
    if hdr.hlg {
        ranges.push("HLG");
    }
    if hdr.dolby_vision {
        ranges.extend(["DOVI", "DOVIWithSDR"]);
    }
    // Un Dolby Vision qui porte une base HDR10 ou HLG : le moteur sans Dolby
    // Vision en lit la base, celui qui l'a en lit tout.
    if hdr.dolby_vision || hdr.hdr10 {
        ranges.push("DOVIWithHDR10");
    }
    if hdr.dolby_vision || hdr.hdr10_plus {
        ranges.push("DOVIWithHDR10Plus");
    }
    if hdr.dolby_vision || hdr.hlg {
        ranges.push("DOVIWithHLG");
    }
    if hdr.dolby_vision_enhancement_layer {
        ranges.extend(["DOVIWithEL", "DOVIWithELHDR10Plus"]);
    }
    ranges
}

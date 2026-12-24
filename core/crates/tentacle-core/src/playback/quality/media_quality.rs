//! Les paliers de qualité du lecteur, et ce que le sélecteur dit de la source.
//!
//! Portage à l'identique de ce que le LECTEUR lit de `utils/mediaQuality.ts`
//! (shared) : `QUALITY_PRESETS`, `formatBitrateMbps`, `extractSourceQuality`.
//! Les badges de la fiche (`extractMediaQuality`) appartiennent à un autre axe.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::source::{QualityMediaItem, QualityMediaStream};
use crate::playback::js_number::{js_number_string, js_round, truthy};
use crate::playback::plan::{TRANSCODE_TIERS, TranscodeTier, reserved_audio_bitrate};

/// La clé d'un palier. ⚠️ Ce sont des clés i18n : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum QualityKey {
    #[serde(rename = "original")]
    Original,
    #[serde(rename = "quality1080pHigh")]
    Quality1080pHigh,
    #[serde(rename = "quality1080p")]
    Quality1080p,
    #[serde(rename = "quality720p")]
    Quality720p,
    #[serde(rename = "quality540p")]
    Quality540p,
    #[serde(rename = "quality360p")]
    Quality360p,
}

impl QualityKey {
    const ALL: [Self; 6] = [
        Self::Original,
        Self::Quality1080pHigh,
        Self::Quality1080p,
        Self::Quality720p,
        Self::Quality540p,
        Self::Quality360p,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Quality1080pHigh => "quality1080pHigh",
            Self::Quality1080p => "quality1080p",
            Self::Quality720p => "quality720p",
            Self::Quality540p => "quality540p",
            Self::Quality360p => "quality360p",
        }
    }

    /// La clé d'un texte ; `None` pour une clé inconnue (un réglage d'avant).
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.as_str() == key)
    }
}

/// Un palier proposé au menu Qualité.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QualityPreset {
    pub key: QualityKey,
    /// Débit max envoyé à Jellyfin (b/s). `null` : pas de plafond (lecture directe).
    pub bitrate: Option<f64>,
    /// Largeur max (px). `null` : pas de redimensionnement.
    pub width: Option<f64>,
    /// Hauteur max (px). `null` : pas de redimensionnement.
    pub height: Option<f64>,
}

/// Toujours en tête de liste : le fichier tel quel, aucun plafond.
pub const ORIGINAL_PRESET: QualityPreset = QualityPreset {
    key: QualityKey::Original,
    bitrate: None,
    width: None,
    height: None,
};

/// Le palier d'une ligne de `TRANSCODE_TIERS`, à un débit total donné.
pub(super) fn tier_preset(tier: &TranscodeTier, bitrate: f64) -> Option<QualityPreset> {
    Some(QualityPreset {
        key: QualityKey::from_key(tier.key)?,
        bitrate: Some(bitrate),
        width: Some(tier.width),
        height: Some(tier.height),
    })
}

/// `QUALITY_PRESETS` — la liste de REPLI, servie quand le débit de la source
/// est inconnu : les cibles des paliers, audio compris, sans « 1080p Haut ».
/// Dans tous les autres cas, c'est `build_quality_ladder` qui fait foi.
pub fn quality_presets() -> Vec<QualityPreset> {
    let tiers = TRANSCODE_TIERS
        .iter()
        .filter(|tier| tier.key != "quality1080pHigh")
        .filter_map(|tier| tier_preset(tier, tier.nominal + reserved_audio_bitrate(Some(tier.height))));
    std::iter::once(ORIGINAL_PRESET).chain(tiers).collect()
}

/// « 30 Mbps », « 4 Mbps », « 1.5 Mbps » — rien ou 0 : chaîne vide (« Originale »).
pub fn format_bitrate_mbps(bps: Option<f64>) -> String {
    let Some(bps) = truthy(bps).filter(|bps| *bps > 0.0) else {
        return String::new();
    };
    let mbps = bps / 1_000_000.0;
    let rounded = if mbps >= 10.0 {
        js_round(mbps)
    } else {
        js_round(mbps * 10.0) / 10.0
    };
    format!("{} Mbps", js_number_string(rounded))
}

/// La définition de la source, dite pour le menu Qualité.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum SourceResolution {
    #[serde(rename = "4K")]
    Uhd,
    #[serde(rename = "1080p")]
    FullHd,
    #[serde(rename = "720p")]
    Hd,
    #[serde(rename = "SD")]
    Sd,
}

/// Forme compacte lue par les sélecteurs de qualité du lecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceQuality {
    pub resolution: Option<SourceResolution>,
    #[serde(rename = "isHDR")]
    pub is_hdr: bool,
    #[serde(rename = "isDolbyVision")]
    pub is_dolby_vision: bool,
    #[serde(rename = "isDolbyAtmos")]
    pub is_dolby_atmos: bool,
}

const EMPTY_SOURCE_QUALITY: SourceQuality = SourceQuality {
    resolution: None,
    is_hdr: false,
    is_dolby_vision: false,
    is_dolby_atmos: false,
};

/// La définition d'une image de cette largeur ; `None` : inconnue.
pub fn source_resolution_from_width(width: Option<f64>) -> Option<SourceResolution> {
    let width = truthy(width)?;
    Some(if width >= 3840.0 {
        SourceResolution::Uhd
    } else if width >= 1920.0 {
        SourceResolution::FullHd
    } else if width >= 1280.0 {
        SourceResolution::Hd
    } else {
        SourceResolution::Sd
    })
}

/// `VideoRangeType` en chaîne comparable ; vide quand Jellyfin l'a rendu en
/// entier : les autres indices (DvProfile, HDR10+) parlent alors.
fn range_text(stream: Option<&QualityMediaStream>) -> String {
    stream
        .and_then(QualityMediaStream::range_text)
        .map(str::to_uppercase)
        .unwrap_or_default()
}

fn detect_dolby_vision(stream: Option<&QualityMediaStream>) -> bool {
    let Some(stream) = stream else {
        return false;
    };
    // `DvProfile` est renseigné même quand la plage arrive en entier : le
    // signal le plus fiable, et le seul sur certains points d'entrée.
    if stream.dv_profile.is_some() {
        return true;
    }
    // Jellyfin dit DOVI, DOLBYVISION ou « DOVI HDR10 » selon la source.
    let range = range_text(Some(stream));
    range.contains("DOVI") || range.contains("DOLBY")
}

fn detect_atmos(stream: Option<&QualityMediaStream>) -> bool {
    let Some(stream) = stream else {
        return false;
    };
    // Le meilleur signal : « Atmos » dans DisplayTitle (Jellyfin l'y écrit
    // d'après le profil du codec) ; à défaut, le codec.
    let title = stream.display_title.as_deref().unwrap_or("").to_lowercase();
    if title.contains("atmos") {
        return true;
    }
    stream.codec.as_deref().unwrap_or("").to_lowercase() == "truehd"
}

/// Tolérant aux titres sans `MediaSources` : tout est alors vide, sans bruit.
pub fn extract_source_quality(item: Option<&QualityMediaItem>) -> SourceQuality {
    let streams = item
        .and_then(|item| item.media_sources.as_deref())
        .and_then(<[_]>::first)
        .and_then(|source| source.media_streams.as_deref())
        .unwrap_or(&[]);
    if streams.is_empty() {
        return EMPTY_SOURCE_QUALITY;
    }
    let video = streams.iter().find(|stream| stream.is_kind("Video"));
    let audio = streams
        .iter()
        .find(|stream| stream.is_kind("Audio") && stream.is_default == Some(true))
        .or_else(|| streams.iter().find(|stream| stream.is_kind("Audio")));

    let mut range = range_text(video);
    if range.is_empty() {
        let hdr10_plus = video.and_then(|video| video.hdr10_plus_present_flag) == Some(true);
        range = if hdr10_plus { "HDR10PLUS" } else { "SDR" }.to_owned();
    }
    let is_dolby_vision = detect_dolby_vision(video);
    SourceQuality {
        resolution: source_resolution_from_width(video.and_then(|video| video.width)),
        is_hdr: range != "SDR" && !is_dolby_vision,
        is_dolby_vision,
        is_dolby_atmos: detect_atmos(audio),
    }
}

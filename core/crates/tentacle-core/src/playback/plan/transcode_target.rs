//! Ce qu'un transcodage demande à Jellyfin — débit vidéo, définition, budget
//! audio — décidé ENSEMBLE et à un seul endroit, pour toutes les plateformes.
//!
//! Portage à l'identique de `utils/transcodeTarget.ts` (shared). Chaque palier
//! est une définition et un PLANCHER : le débit vidéo sous lequel une scène
//! d'action se décompose à cette définition (mesuré au banc du 03/10). Sous
//! le plancher on descend d'une définition plutôt que d'affamer l'encodeur.
//! `MaxWidth` et `MaxHeight` accompagnent toujours le débit, pour que le
//! palier affiché soit celui que Jellyfin produit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::js_number::{js_round, js_truthy, truthy};

/// Un palier de transcodage. ⚠️ `key` est une clé i18n : elle ne se renomme pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TranscodeTier {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub width: f64,
    pub height: f64,
    /// Débit vidéo visé (H.264, 24 à 30 i/s).
    pub nominal: f64,
    /// Débit vidéo sous lequel l'action se décompose à cette définition.
    pub floor: f64,
}

const fn tier(key: &'static str, width: f64, height: f64, nominal: f64, floor: f64) -> TranscodeTier {
    TranscodeTier {
        key,
        width,
        height,
        nominal,
        floor,
    }
}

/// Du plus lourd au plus léger. Le 540p (la classe native de Jellyfin)
/// remplace le 480p ; tous les planchers dépassent les seuils où Jellyfin
/// réduirait lui-même la définition.
pub const TRANSCODE_TIERS: [TranscodeTier; 5] = [
    tier("quality1080pHigh", 1920.0, 1080.0, 20_000_000.0, 12_000_000.0),
    tier("quality1080p", 1920.0, 1080.0, 8_000_000.0, 6_500_000.0),
    tier("quality720p", 1280.0, 720.0, 4_000_000.0, 3_000_000.0),
    tier("quality540p", 960.0, 540.0, 2_400_000.0, 1_200_000.0),
    tier("quality360p", 640.0, 360.0, 1_000_000.0, 600_000.0),
];

/// Débit réservé à l'audio : 5.1 en AAC à partir du 720p, stéréo en dessous.
pub fn reserved_audio_bitrate(height: Option<f64>) -> f64 {
    if height.unwrap_or(1080.0) >= 720.0 {
        384_000.0
    } else {
        128_000.0
    }
}

/// Canaux audio du transcodage, sur la même frontière que le budget.
pub fn audio_channels_for(height: Option<f64>) -> f64 {
    if height.unwrap_or(1080.0) >= 720.0 { 6.0 } else { 2.0 }
}

/// Efficacité d'un codec face au H.264 — les facteurs de Jellyfin
/// (`GetVideoBitrateScaleFactor`) : un HEVC à 2 Mb/s vaut un H.264 à 3,3.
pub fn codec_efficiency(codec: Option<&str>) -> f64 {
    match codec.unwrap_or("").to_lowercase().as_str() {
        "hevc" | "h265" | "vp9" => 0.6,
        "av1" => 0.5,
        _ => 1.0,
    }
}

/// Au-delà de 30 i/s, chaque palier a besoin de plus de débit (la règle de Jellyfin).
pub fn frame_rate_factor(fps: Option<f64>) -> f64 {
    match truthy(fps) {
        Some(fps) if fps > 30.0 => (fps / 30.0).sqrt(),
        _ => 1.0,
    }
}

/// Largeur d'un palier d'après sa hauteur ; 16:9 pour une hauteur hors tableau.
pub fn tier_width(height: Option<f64>) -> f64 {
    let Some(height) = truthy(height) else {
        return 1920.0;
    };
    match TRANSCODE_TIERS.iter().find(|tier| tier.height == height) {
        Some(tier) => tier.width,
        None => js_round((height * 16.0) / 9.0 / 2.0) * 2.0,
    }
}

/// Le budget d'un transcodage : la part vidéo, la part audio, la définition.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TranscodeTarget {
    pub video_bitrate: f64,
    pub audio_bitrate: f64,
    pub audio_channels: f64,
    pub max_width: f64,
    /// Absente : la définition de la source, bornée par `maxWidth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_height: Option<f64>,
}

/// Le moins qu'on demande jamais à un encodeur vidéo.
const MIN_VIDEO_BITRATE: f64 = 300_000.0;

/// Le transcodage d'un débit TOTAL (celui d'un palier, ou d'un repli).
///
/// `copied_audio_bitrate` : le son part tel quel — c'est SON débit qui sort
/// du budget de l'image, et non celui d'un AAC converti. Jellyfin ne copie
/// d'ailleurs la piste que si `AudioBitrate` la couvre.
pub fn transcode_target(total_bitrate: f64, height: Option<f64>, copied_audio_bitrate: Option<f64>) -> TranscodeTarget {
    let audio_bitrate = match copied_audio_bitrate {
        Some(copied) if js_truthy(copied) && copied > 0.0 => copied,
        _ => reserved_audio_bitrate(height),
    };
    TranscodeTarget {
        // `Math.max` : un NaN l'emporte, là où `f64::max` l'ignorerait.
        video_bitrate: js_max(total_bitrate - audio_bitrate, MIN_VIDEO_BITRATE),
        audio_bitrate,
        audio_channels: audio_channels_for(height),
        max_width: tier_width(height),
        max_height: truthy(height),
    }
}

/// `Math.max(a, b)` de JavaScript.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    #[test]
    fn a_tier_keeps_its_definition_and_takes_the_audio_out_of_the_budget() {
        let target = transcode_target(8_384_000.0, Some(1080.0), None);
        assert_eq!(target.video_bitrate, 8_000_000.0);
        assert_eq!(target.audio_bitrate, 384_000.0);
        assert_eq!((target.max_width, target.max_height), (1920.0, Some(1080.0)));
    }

    #[test]
    fn below_720p_the_audio_is_stereo() {
        let target = transcode_target(1_128_000.0, Some(360.0), None);
        assert_eq!((target.audio_bitrate, target.audio_channels), (128_000.0, 2.0));
    }

    #[test]
    fn an_off_table_height_is_sixteen_ninths_and_even() {
        assert_eq!(tier_width(Some(480.0)), 854.0);
        assert_eq!(tier_width(Some(0.0)), 1920.0);
        assert_eq!(tier_width(None), 1920.0);
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        total_bitrate: f64,
        height: Option<f64>,
        copied_audio_bitrate: Option<f64>,
        codec: Option<String>,
        fps: Option<f64>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Expected {
        target: TranscodeTarget,
        reserved_audio_bitrate: f64,
        audio_channels: f64,
        tier_width: f64,
        codec_efficiency: f64,
        frame_rate_factor: f64,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Expected>("playback/transcodeTarget.cases.json");
        assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let name = &case.name;
            assert_eq!(
                transcode_target(input.total_bitrate, input.height, input.copied_audio_bitrate),
                case.expected.target,
                "target — {name}"
            );
            assert_eq!(
                reserved_audio_bitrate(input.height),
                case.expected.reserved_audio_bitrate,
                "audio — {name}"
            );
            assert_eq!(
                audio_channels_for(input.height),
                case.expected.audio_channels,
                "canaux — {name}"
            );
            assert_eq!(tier_width(input.height), case.expected.tier_width, "largeur — {name}");
            assert_eq!(
                codec_efficiency(input.codec.as_deref()),
                case.expected.codec_efficiency,
                "codec — {name}"
            );
            assert_eq!(
                frame_rate_factor(input.fps),
                case.expected.frame_rate_factor,
                "cadence — {name}"
            );
        }
    }
}

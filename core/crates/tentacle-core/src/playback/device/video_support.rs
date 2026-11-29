//! L'image d'un fichier se décode-t-elle en MATÉRIEL sur cet appareil ? — la
//! moitié vidéo du verdict (`verdict.rs`).
//!
//! Portage à l'identique de `deviceVideoSupport.ts` (shared). Ce qui décide :
//! le décodeur du codec, son profil, sa profondeur (10 bits), la définition et
//! la cadence (le test de Media3 : points de performance, sinon
//! `areSizeAndRateSupported`), et pour le Dolby Vision le profil. Le NIVEAU ne
//! décide pas : relevé dans le profil, il refuserait à tort des fichiers que
//! le décodeur lit (un H.264 de niveau 5.1 en 1080p, courant) — la taille et
//! la cadence sont le vrai test.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::{js_max_of, js_min};
use super::media_profile::{DeviceMediaProfile, VideoDecoderCaps, hardware_decoder};
use crate::playback::js_number::{js_truthy, truthy};
use crate::text::js_trim;

/// `VideoRangeType` de Jellyfin : une CHAÎNE sur certains points d'entrée, un
/// ENTIER (index d'énumération) sur d'autres. Seule la chaîne se lit ici.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum DeviceVideoRangeType {
    Name(String),
    Index(f64),
}

/// La piste vidéo, telle que la fiche la décrit (champs de Jellyfin,
/// `MediaStream` de `types/media.ts` : seuls les champs lus par la règle).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct DeviceVideoSource {
    pub codec: Option<String>,
    pub profile: Option<String>,
    pub bit_depth: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub real_frame_rate: Option<f64>,
    pub average_frame_rate: Option<f64>,
    pub video_range_type: Option<DeviceVideoRangeType>,
    pub dv_profile: Option<f64>,
    pub dv_bl_signal_compatibility_id: Option<f64>,
}

/// Pourquoi l'image doit être convertie, avec les mots de Jellyfin (`TranscodeReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum DeviceVideoReason {
    VideoCodecNotSupported,
    VideoProfileNotSupported,
    VideoBitDepthNotSupported,
    VideoResolutionNotSupported,
    VideoFramerateNotSupported,
    VideoRangeTypeNotSupported,
}

impl DeviceVideoReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VideoCodecNotSupported => "VideoCodecNotSupported",
            Self::VideoProfileNotSupported => "VideoProfileNotSupported",
            Self::VideoBitDepthNotSupported => "VideoBitDepthNotSupported",
            Self::VideoResolutionNotSupported => "VideoResolutionNotSupported",
            Self::VideoFramerateNotSupported => "VideoFramerateNotSupported",
            Self::VideoRangeTypeNotSupported => "VideoRangeTypeNotSupported",
        }
    }
}

/// Le nom de codec de Jellyfin, quelle que soit l'étiquette du conteneur.
pub fn normalize_video_codec(codec: Option<&str>) -> String {
    let codec = codec.unwrap_or_default().to_lowercase();
    let known = match codec.as_str() {
        "avc" | "h.264" | "avc1" => "h264",
        "h265" | "h.265" | "hvc1" | "hev1" | "dvhe" | "dvh1" => "hevc",
        "av01" => "av1",
        "mpeg2" | "mpeg2video" => "mpeg2video",
        "wvc1" | "vc-1" => "vc1",
        _ => return codec,
    };
    known.to_owned()
}

/// Les profils de décodeur qui lisent un profil de source, par codec. Un
/// profil de source absent de cette table ne se contrôle pas (jamais de refus
/// sur un nom inconnu).
fn read_by(codec: &str, source_profile: &str) -> Option<&'static [&'static str]> {
    let readers: &'static [&'static str] = match (codec, source_profile) {
        ("h264", "constrained baseline") => &["constrained baseline", "baseline", "main", "high"],
        ("h264", "baseline") => &["baseline", "main", "high"],
        ("h264", "main") => &["main", "high"],
        ("h264", "high") => &["high"],
        ("h264", "high 10") => &["high 10"],
        ("h264", "high 4:2:2") => &["high 4:2:2"],
        ("h264", "high 4:4:4 predictive") => &["high 4:4:4 predictive"],
        ("hevc", "main") => &["main", "main 10"],
        ("hevc", "main still picture") => &["main still picture", "main", "main 10"],
        ("hevc", "main 10") => &["main 10"],
        ("hevc", "rext") => &["rext"],
        ("vp9", "profile 0") => &["profile 0", "profile 2"],
        ("vp9", "profile 1") => &["profile 1", "profile 3"],
        ("vp9", "profile 2") => &["profile 2"],
        ("vp9", "profile 3") => &["profile 3"],
        ("av1", "main") => &["main"],
        ("av1", "high") => &["high"],
        ("av1", "professional") => &["professional"],
        ("mpeg2video", "simple") => &["simple", "main", "high"],
        ("mpeg2video", "main") => &["main", "high"],
        ("mpeg2video", "high") => &["high"],
        _ => return None,
    };
    Some(readers)
}

fn profile_readable(decoder: &VideoDecoderCaps, codec: &str, source_profile: Option<&str>) -> bool {
    let wanted = source_profile.map(|profile| js_trim(profile).to_lowercase());
    let Some(wanted) = wanted.filter(|wanted| !wanted.is_empty()) else {
        return true;
    };
    if decoder.profiles.is_empty() {
        return true;
    }
    let Some(readers) = read_by(codec, &wanted) else {
        return true;
    };
    let declared: Vec<String> = decoder.profiles.iter().map(|profile| profile.to_lowercase()).collect();
    readers
        .iter()
        .any(|reader| declared.iter().any(|profile| profile == reader))
}

/// La cadence du fichier : la réelle, sinon la moyenne ; `None` inconnue.
pub fn source_frame_rate(video: &DeviceVideoSource) -> Option<f64> {
    let fps = truthy(video.real_frame_rate).or(video.average_frame_rate)?;
    (js_truthy(fps) && fps > 0.0).then_some(fps)
}

/// La cadence la plus haute que le décodeur tient à cette définition : le plus
/// petit point testé qui la couvre (en surface), sinon le plus grand si la
/// définition reste dans ce que le décodeur annonce (4096 × 2160, 1920 × 1088).
/// `None` : aucun point relevé — seule la définition annoncée compte alors.
fn max_frame_rate_at(decoder: &VideoDecoderCaps, width: f64, height: f64) -> Option<f64> {
    let mut sorted = decoder.sizes.clone();
    // Le tri de JavaScript : stable, un écart nul (ou NaN) laisse l'ordre.
    sorted.sort_by(|a, b| {
        let difference = a.width * a.height - b.width * b.height;
        if difference < 0.0 {
            Ordering::Less
        } else if difference > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    let covering = sorted.iter().find(|point| point.width * point.height >= width * height);
    covering.or(sorted.last()).map(|point| point.max_frame_rate)
}

/// Profil Dolby Vision de la source (5, 7, 8…), ou `None` : pas de Dolby Vision.
pub fn dolby_vision_profile(video: &DeviceVideoSource) -> Option<f64> {
    if let Some(profile) = video.dv_profile.filter(|profile| *profile > 0.0) {
        return Some(profile);
    }
    let range = match &video.video_range_type {
        Some(DeviceVideoRangeType::Name(name)) => name.to_uppercase(),
        _ => String::new(),
    };
    // « DOVI » nu : aucune base lisible autrement — le profil 5.
    (range == "DOVI").then_some(5.0)
}

/// Le Dolby Vision se lit-il ? Le profil 5 exige son décodeur (aucune base
/// HDR10 ni SDR à lire autrement : sans lui, des couleurs vertes et
/// violettes). Les profils 7 (réécrit en 8.1 par `DvCompatRenderer`) et 8 se
/// lisent par le décodeur Dolby Vision s'il existe, sinon par leur base HEVC
/// (Media3) : ils suivent la règle du HEVC.
fn dolby_vision_readable(profile: &DeviceMediaProfile, video: &DeviceVideoSource) -> bool {
    let dv = dolby_vision_profile(video);
    let baseless = dv == Some(5.0) || (dv.is_some() && video.dv_bl_signal_compatibility_id == Some(0.0));
    !baseless || profile.hdr.dolby_vision_profiles.contains(&5.0)
}

/// `None` : l'image se décode en matériel telle quelle ; sinon pourquoi pas.
pub fn video_unsupported_reason(profile: &DeviceMediaProfile, video: &DeviceVideoSource) -> Option<DeviceVideoReason> {
    let codec = normalize_video_codec(video.codec.as_deref());
    let Some(decoder) = hardware_decoder(profile, &codec) else {
        return Some(DeviceVideoReason::VideoCodecNotSupported);
    };
    if !profile_readable(decoder, &codec, video.profile.as_deref()) {
        return Some(DeviceVideoReason::VideoProfileNotSupported);
    }
    if video.bit_depth.unwrap_or(8.0) > 8.0 && !decoder.ten_bit {
        return Some(DeviceVideoReason::VideoBitDepthNotSupported);
    }
    let width = video.width.unwrap_or(0.0);
    let height = video.height.unwrap_or(0.0);
    if (decoder.max_width > 0.0 && width > decoder.max_width)
        || (decoder.max_height > 0.0 && height > decoder.max_height)
    {
        return Some(DeviceVideoReason::VideoResolutionNotSupported);
    }
    if width > 0.0 && height > 0.0 {
        let max_fps = max_frame_rate_at(decoder, width, height);
        if max_fps == Some(0.0) {
            return Some(DeviceVideoReason::VideoResolutionNotSupported);
        }
        if let (Some(max_fps), Some(fps)) = (max_fps, source_frame_rate(video))
            && fps > max_fps + 0.5
        {
            return Some(DeviceVideoReason::VideoFramerateNotSupported);
        }
    }
    if !dolby_vision_readable(profile, video) {
        return Some(DeviceVideoReason::VideoRangeTypeNotSupported);
    }
    None
}

/// La définition la plus haute qu'un TRANSCODAGE doit viser : celle de la
/// sortie (un 4K converti pour un écran 1080p ne coûte que du serveur), bornée
/// par ce que le décodeur H.264 tient à cette cadence — la sortie que Jellyfin
/// produit toujours, le HEVC n'étant permis que par l'administrateur.
/// `None` : la définition de la source passe.
pub fn transcode_max_height(profile: &DeviceMediaProfile, video: &DeviceVideoSource) -> Option<f64> {
    let height = video.height.unwrap_or(0.0);
    if height <= 0.0 {
        return None;
    }
    let fps = source_frame_rate(video).unwrap_or(24.0);
    let decodable: Vec<f64> = hardware_decoder(profile, "h264")
        .map(|h264| {
            h264.sizes
                .iter()
                .filter(|point| point.max_frame_rate + 0.5 >= fps)
                .map(|point| point.height)
                .collect()
        })
        .unwrap_or_default();
    let decoder_cap = if decodable.is_empty() {
        1080.0
    } else {
        js_max_of(decodable)
    };
    let display_cap = if profile.display.height > 0.0 {
        profile.display.height
    } else {
        decoder_cap
    };
    let cap = js_min(decoder_cap, display_cap);
    (height > cap).then_some(cap)
}

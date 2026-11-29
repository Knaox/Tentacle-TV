//! La diffusion vers un téléviseur SANS l'app (Google Cast, récepteur média
//! par défaut de Google) : le téléphone ne lit rien, il dit au récepteur quoi
//! ouvrir. Le récepteur est un MOTEUR comme un autre — il déclare ce qu'il
//! décode, et la règle commune (`engine_transcoding_profiles`) en tire ce
//! qu'il faut demander à Jellyfin.
//!
//! Portage à l'identique de `castProfile.ts` (shared). Déclaration
//! volontairement PRUDENTE : le récepteur par défaut tourne sur toute la gamme
//! (Chromecast de 2013 compris), et l'app n'a aucun moyen fiable de connaître
//! ses décodeurs. Le H.264 8 bits jusqu'au niveau 4.1 en 1080p, l'AAC stéréo :
//! ce que TOUS lisent. Le HEVC, le HDR et le son multicanal seraient une
//! promesse qu'un modèle plus ancien ne tiendrait pas — un écran noir sur la
//! TV, sans message.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::jellyfin_profile::{
    DeviceCodecProfile, DeviceDirectPlayProfile, DeviceProfileCondition, DeviceProfileConditionKind,
    DeviceProfileMediaType, DeviceSubtitleMethod, DeviceSubtitleProfile,
};
use crate::playback::engines::{EngineCapabilities, HdrSupport, SegmentContainer};
use crate::playback::js_number::{js_number_string, js_truthy};
use crate::playback::plan::{TranscodingProfile, TranscodingProfileOptions, engine_transcoding_profiles};

/// Le récepteur par défaut, comme moteur (`CAST_ENGINE`).
pub fn cast_engine() -> EngineCapabilities {
    EngineCapabilities {
        engine: "cast".to_owned(),
        video_codecs: vec!["h264".to_owned()],
        hdr: HdrSupport {
            hdr10: false,
            hdr10_plus: false,
            hlg: false,
            dolby_vision: false,
            dolby_vision_enhancement_layer: false,
        },
        audio_codecs: vec!["aac".to_owned(), "mp3".to_owned()],
        max_audio_channels: 2.0,
        audio_output: None,
        segment_container: SegmentContainer::Ts,
    }
}

/// Le plafond d'image du récepteur : 1080p, H.264 niveau 4.1, 8 bits.
pub const CAST_MAX_WIDTH: f64 = 1920.0;
pub const CAST_MAX_HEIGHT: f64 = 1080.0;
const CAST_H264_MAX_LEVEL: &str = "41";

/// Les sous-titres texte que Jellyfin sert en WebVTT au récepteur.
pub const CAST_TEXT_SUBTITLES: [&str; 6] = ["vtt", "webvtt", "srt", "subrip", "ass", "ssa"];

/// Débit par défaut vers le récepteur : un Wi-Fi domestique, pas un câble.
pub const CAST_DEFAULT_MAX_BITRATE: f64 = 20_000_000.0;

/// Le `DeviceProfile` d'une diffusion (champs de Jellyfin : seuls ceux que la règle écrit).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct CastDeviceProfile {
    pub max_streaming_bitrate: f64,
    pub max_static_bitrate: f64,
    pub music_streaming_transcoding_bitrate: f64,
    pub direct_play_profiles: Vec<DeviceDirectPlayProfile>,
    pub transcoding_profiles: Vec<TranscodingProfile>,
    pub codec_profiles: Vec<DeviceCodecProfile>,
    pub subtitle_profiles: Vec<DeviceSubtitleProfile>,
}

fn direct_play(container: &str, kind: DeviceProfileMediaType) -> DeviceDirectPlayProfile {
    DeviceDirectPlayProfile {
        container: container.to_owned(),
        kind,
        video_codec: None,
        audio_codec: None,
    }
}

/// Une borne facultative (`IsRequired: false`) d'un codec.
fn limit(condition: DeviceProfileConditionKind, property: &str, value: impl Into<String>) -> DeviceProfileCondition {
    DeviceProfileCondition {
        condition,
        property: property.to_owned(),
        value: value.into(),
        is_required: Some(false),
    }
}

/// Le `DeviceProfile` envoyé à Jellyfin pour une diffusion. Lecture directe
/// d'un MP4 H.264 + AAC/MP3 seulement ; tout le reste se transcode en HLS (TS,
/// H.264, AAC) — le seul format que le récepteur par défaut lit partout.
///
/// Sous-titres : un sous-titre TEXTE (SRT, ASS, WebVTT…) reste séparé
/// (`External`) — Jellyfin le convertit en WebVTT à la volée ; une image (PGS,
/// VobSub, DVB) est gravée par le serveur (`Encode`) — jamais un format que la
/// TV ignorerait en silence.
pub fn build_cast_device_profile(max_bitrate: Option<f64>) -> CastDeviceProfile {
    use DeviceProfileConditionKind::{EqualsAny, LessThanEqual};
    let engine = cast_engine();
    let direct_play_profiles = vec![
        DeviceDirectPlayProfile {
            video_codec: Some("h264".to_owned()),
            audio_codec: Some(engine.audio_codecs.join(",")),
            ..direct_play("mp4,m4v", DeviceProfileMediaType::Video)
        },
        direct_play("mp3", DeviceProfileMediaType::Audio),
        direct_play("aac,m4a", DeviceProfileMediaType::Audio),
    ];
    let codec_profiles = vec![
        DeviceCodecProfile {
            kind: DeviceProfileMediaType::Video,
            codec: Some("h264".to_owned()),
            conditions: vec![
                limit(LessThanEqual, "VideoLevel", CAST_H264_MAX_LEVEL),
                limit(LessThanEqual, "VideoBitDepth", "8"),
                limit(LessThanEqual, "Width", js_number_string(CAST_MAX_WIDTH)),
                limit(LessThanEqual, "Height", js_number_string(CAST_MAX_HEIGHT)),
                limit(EqualsAny, "VideoRangeType", "SDR"),
            ],
        },
        DeviceCodecProfile {
            kind: DeviceProfileMediaType::VideoAudio,
            codec: None,
            conditions: vec![limit(
                LessThanEqual,
                "AudioChannels",
                js_number_string(engine.max_audio_channels),
            )],
        },
    ];
    let subtitle = |format: &str, method| DeviceSubtitleProfile {
        format: format.to_owned(),
        method,
    };
    let subtitle_profiles = CAST_TEXT_SUBTITLES
        .into_iter()
        .map(|format| subtitle(format, DeviceSubtitleMethod::External))
        .chain(
            ["pgssub", "dvdsub", "dvbsub"]
                .into_iter()
                .map(|format| subtitle(format, DeviceSubtitleMethod::Encode)),
        )
        .collect();
    let bitrate = match max_bitrate {
        Some(requested) if js_truthy(requested) && requested > 0.0 => requested,
        _ => CAST_DEFAULT_MAX_BITRATE,
    };
    CastDeviceProfile {
        max_streaming_bitrate: bitrate,
        max_static_bitrate: bitrate,
        music_streaming_transcoding_bitrate: 192_000.0,
        direct_play_profiles,
        transcoding_profiles: engine_transcoding_profiles(&engine, &TranscodingProfileOptions::default()),
        codec_profiles,
        subtitle_profiles,
    }
}

/// Le type MIME annoncé au récepteur : il choisit son lecteur (HLS ou
/// progressif) d'après lui, jamais d'après l'URL — celles de Jellyfin n'ont
/// pas toujours d'extension.
pub fn cast_content_type(direct_play: bool, container: Option<&str>) -> &'static str {
    if !direct_play {
        return "application/x-mpegURL";
    }
    match container.unwrap_or_default().to_lowercase().as_str() {
        "mp3" => "audio/mpeg",
        "aac" | "m4a" => "audio/mp4",
        _ => "video/mp4",
    }
}

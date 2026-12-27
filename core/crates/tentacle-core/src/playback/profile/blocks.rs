//! Les briques communes des profils d'appareil du web et de mpv.
//!
//! Portage à l'identique de `apps/web/src/lib/deviceProfile/blocks.ts` (l'ancien
//! web, gelé). Ce qui diffère d'un lecteur à l'autre reste dans sa variante.

use crate::playback::device::{
    DeviceCodecProfile, DeviceProfileCondition, DeviceProfileConditionKind, DeviceProfileMediaType,
    DeviceSubtitleMethod, DeviceSubtitleProfile, av_player_hevc_tag_condition,
};
use crate::playback::plan::TranscodingProfile;

pub const MUSIC_BITRATE: f64 = 384_000.0;

pub fn limit(property: &str, value: &str) -> DeviceProfileCondition {
    DeviceProfileCondition {
        condition: DeviceProfileConditionKind::LessThanEqual,
        property: property.to_owned(),
        value: value.to_owned(),
        is_required: Some(false),
    }
}

/// H.264 : niveau maximal et 16 trames de référence.
pub fn h264_conditions(max_level: &str) -> Vec<DeviceProfileCondition> {
    vec![limit("VideoLevel", max_level), limit("RefFrames", "16")]
}

/// Les plages dynamiques affichables : c'est elle qui évite à Jellyfin de
/// convertir le HDR en SDR (une recompression de l'image entière).
pub fn dynamic_range_condition(ranges: &[String]) -> DeviceProfileCondition {
    DeviceProfileCondition {
        condition: DeviceProfileConditionKind::EqualsAny,
        property: "VideoRangeType".to_owned(),
        value: ranges.join("|"),
        is_required: Some(false),
    }
}

/// HEVC : niveau 183 (6.1), 16 trames de référence, les plages — et, sous
/// AVFoundation (Safari), l'étiquette `hvc1` / `dvh1`.
pub fn hevc_conditions(ranges: &[String], av_foundation: bool) -> Vec<DeviceProfileCondition> {
    let mut conditions = vec![limit("VideoLevel", "183"), limit("RefFrames", "16")];
    conditions.push(dynamic_range_condition(ranges));
    if av_foundation {
        conditions.push(av_player_hevc_tag_condition());
    }
    conditions
}

/// Le son : tant de canaux au plus.
pub fn channels(max: &str) -> DeviceCodecProfile {
    DeviceCodecProfile {
        kind: DeviceProfileMediaType::VideoAudio,
        codec: None,
        conditions: vec![limit("AudioChannels", max)],
    }
}

/// Le son : 6 canaux au plus.
pub fn audio_profile_6_channels() -> DeviceCodecProfile {
    channels("6")
}

fn hls_profile(container: &str, video_codec: &str, audio_codec: &str, max_channels: &str) -> TranscodingProfile {
    TranscodingProfile {
        container: container.to_owned(),
        kind: "Video".to_owned(),
        video_codec: Some(video_codec.to_owned()),
        audio_codec: Some(audio_codec.to_owned()),
        protocol: "hls".to_owned(),
        copy_timestamps: Some(true),
        context: Some("Streaming".to_owned()),
        max_audio_channels: Some(max_channels.to_owned()),
        min_segments: Some(1.0),
        break_on_non_key_frames: Some(false),
    }
}

/// HLS en segments TS — le repli universel des navigateurs.
pub fn hls_ts_profile(video_codec: &str, audio_codec: &str, max_channels: &str) -> TranscodingProfile {
    hls_profile("ts", video_codec, audio_codec, max_channels)
}

/// HLS en fMP4 — le seul conteneur qui laisse le serveur COPIER la vidéo.
pub fn hls_fmp4_profile(video_codec: &str, audio_codec: &str, max_channels: &str) -> TranscodingProfile {
    hls_profile("mp4", video_codec, audio_codec, max_channels)
}

/// Transcodage du son seul.
pub fn audio_only_profile() -> TranscodingProfile {
    TranscodingProfile {
        container: "mp4".to_owned(),
        kind: "Audio".to_owned(),
        video_codec: None,
        audio_codec: Some("aac".to_owned()),
        protocol: "hls".to_owned(),
        copy_timestamps: None,
        context: Some("Streaming".to_owned()),
        max_audio_channels: Some("6".to_owned()),
        min_segments: None,
        break_on_non_key_frames: None,
    }
}

pub fn subtitles(formats: &[&str], method: DeviceSubtitleMethod) -> Vec<DeviceSubtitleProfile> {
    formats
        .iter()
        .map(|format| DeviceSubtitleProfile {
            format: (*format).to_owned(),
            method,
        })
        .collect()
}

/// Sous-titres texte servis en pistes séparées (navigateur et mpv).
pub fn text_subtitles() -> Vec<DeviceSubtitleProfile> {
    subtitles(
        &["vtt", "ass", "ssa", "srt", "sub", "subrip"],
        DeviceSubtitleMethod::External,
    )
}

/// Sous-titres image que le lecteur dessine LUI-MÊME, depuis le fichier (mpv).
/// Le fichier part alors tel quel : les faire incruster obligeait Jellyfin à
/// réencoder toute l'image — le HDR et le Dolby Vision y passaient en SDR.
/// `Embed` ne vaut qu'en lecture directe et pour une piste DU fichier : sur une
/// conversion, ou pour un `.sup` posé à côté, Jellyfin revient de lui-même à
/// l'incrustation.
pub fn embedded_bitmap_subtitles() -> Vec<DeviceSubtitleProfile> {
    subtitles(&["pgssub", "dvdsub", "dvbsub"], DeviceSubtitleMethod::Embed)
}

/// Sous-titres image : le PGS dessiné par le client (lecteurs web), sauf
/// après un échec de son rendu ; VOBSUB et DVB toujours incrustés.
pub fn bitmap_subtitles(pgs_client_unavailable: bool) -> Vec<DeviceSubtitleProfile> {
    let pgs = if pgs_client_unavailable {
        DeviceSubtitleMethod::Encode
    } else {
        DeviceSubtitleMethod::External
    };
    let mut profiles = subtitles(&["pgssub"], pgs);
    profiles.extend(subtitles(&["dvdsub", "dvbsub"], DeviceSubtitleMethod::Encode));
    profiles
}

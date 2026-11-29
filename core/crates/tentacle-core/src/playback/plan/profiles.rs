//! Les profils de TRANSCODAGE d'un `DeviceProfile`, tirés de ce que lit le
//! moteur — pour les lecteurs qui laissent Jellyfin fabriquer l'URL
//! (`PlaybackInfo` : mobile, web).
//!
//! Portage à l'identique de `engineProfiles.ts` (shared). La règle est celle
//! de `plan_stream` : le HEVC en tête quand le moteur le décode, le son copié
//! quand il le lit, jamais d'AC3 en fMP4.
//!
//! ⚠️ Jellyfin prend le PREMIER profil vidéo : un profil « H.264 seul » placé
//! devant rendait le HEVC inaccessible. Le repli H.264 + AAC en TS vient donc
//! APRÈS celui du moteur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::audio::{audio_codec_param, segment_audio_codecs};
use super::stream_plan::segment_video_codecs;
use crate::playback::engines::{EngineCapabilities, SegmentContainer};
use crate::playback::js_number::js_number_string;

/// Les seuls codecs audio que Jellyfin garde dans un profil HLS en TS, quoi
/// qu'on y déclare (mesuré sur 10.11) : c'est le tri de PlaybackInfo, pas une
/// limite du conteneur.
pub const JELLYFIN_TS_PROFILE_AUDIO: [&str; 4] = ["aac", "ac3", "eac3", "mp3"];

/// Un profil de transcodage, champs de Jellyfin. Les champs absents ne
/// s'écrivent pas : le profil audio n'a ni `VideoCodec` ni `MinSegments`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export, optional_fields)]
pub struct TranscodingProfile {
    pub container: String,
    #[serde(rename = "Type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    pub protocol: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_timestamps: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_audio_channels: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_segments: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub break_on_non_key_frames: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct TranscodingProfileOptions {
    pub min_segments: Option<f64>,
    pub break_on_non_key_frames: Option<bool>,
    pub source_audio_codec: Option<String>,
    /// Faux : ni le repli H.264 + AAC en TS, ni l'AAC du profil audio — pour
    /// un moteur qui ne les décode pas (le lecteur web du bureau CEF).
    pub universal_fallback: Option<bool>,
}

/// Le conteneur du profil : celui du moteur, sauf si la piste lue ne passerait
/// pas en TS par PlaybackInfo alors que le moteur la lit et que le fMP4 la
/// porte (un DTS sous mpv) — le fMP4 garde alors le son d'origine.
fn profile_container(engine: &EngineCapabilities, source_audio_codec: Option<&str>) -> SegmentContainer {
    let codec = source_audio_codec.map(str::to_lowercase).unwrap_or_default();
    if engine.segment_container != SegmentContainer::Ts
        || codec.is_empty()
        || JELLYFIN_TS_PROFILE_AUDIO.contains(&codec.as_str())
    {
        return engine.segment_container;
    }
    let as_fmp4 = EngineCapabilities {
        segment_container: SegmentContainer::Mp4,
        ..engine.clone()
    };
    if segment_audio_codecs(&as_fmp4).contains(&codec) {
        SegmentContainer::Mp4
    } else {
        SegmentContainer::Ts
    }
}

fn video_profile(
    options: &TranscodingProfileOptions,
    container: &str,
    video: String,
    audio: String,
    channels: String,
) -> TranscodingProfile {
    TranscodingProfile {
        container: container.to_owned(),
        kind: "Video".to_owned(),
        video_codec: Some(video),
        audio_codec: Some(audio),
        protocol: "hls".to_owned(),
        copy_timestamps: Some(true),
        context: Some("Streaming".to_owned()),
        max_audio_channels: Some(channels),
        min_segments: Some(options.min_segments.unwrap_or(2.0)),
        break_on_non_key_frames: Some(options.break_on_non_key_frames.unwrap_or(true)),
    }
}

pub fn engine_transcoding_profiles(
    engine: &EngineCapabilities,
    options: &TranscodingProfileOptions,
) -> Vec<TranscodingProfile> {
    let source = options.source_audio_codec.as_deref();
    let container = profile_container(engine, source);
    let segments = EngineCapabilities {
        segment_container: container,
        ..engine.clone()
    };
    let primary = video_profile(
        options,
        container.as_str(),
        segment_video_codecs(&segments).join(","),
        audio_codec_param(&segments, source),
        js_number_string(engine.max_audio_channels),
    );
    let universal = options.universal_fallback != Some(false);
    // Le repli universel, si le profil du moteur n'en est pas déjà un.
    let already_universal = primary.container == "ts"
        && primary.video_codec.as_deref() == Some("h264")
        && primary.audio_codec.as_deref() == Some("aac");
    let mut profiles = vec![primary];
    if universal && !already_universal {
        profiles.push(video_profile(
            options,
            "ts",
            "h264".to_owned(),
            "aac".to_owned(),
            "6".to_owned(),
        ));
    }
    let audio_only = if universal {
        "aac".to_owned()
    } else {
        segment_audio_codecs(&segments)[0].clone()
    };
    profiles.push(TranscodingProfile {
        container: "mp4".to_owned(),
        kind: "Audio".to_owned(),
        video_codec: None,
        audio_codec: Some(audio_only),
        protocol: "hls".to_owned(),
        copy_timestamps: None,
        context: Some("Streaming".to_owned()),
        max_audio_channels: Some("6".to_owned()),
        min_segments: None,
        break_on_non_key_frames: None,
    });
    profiles
}

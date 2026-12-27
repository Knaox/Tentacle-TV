//! L'APPAREIL : ce qu'il décode vraiment (profil relevé), le moteur qui en découle, le verdict de lecture, le mode Lite.
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript, prouvé
//! par les cas communs `core/parity/playback/device.*.cases.json`.

mod audio_cost;
mod cast;
mod engines;
mod hevc_tag;
mod jellyfin_profile;
mod js_match;
mod js_math;
mod js_number_parse;
mod js_url;
mod lite;
mod media_profile;
mod media_profile_parse;
mod mobile_engine;
mod mpv_guard;
mod network_shortfall;
mod rights;
mod rights_ladder;
mod rights_quality;
mod rights_query;
mod rights_stream;
mod rights_verdict;
mod screen_mode;
mod verdict;
mod verdict_types;
mod video_support;

pub use audio_cost::{A53_SLOWDOWN, DeviceAudioSource, audio_cost_codec, audio_decode_cost_per_mille};
pub use cast::{
    CAST_DEFAULT_MAX_BITRATE, CAST_MAX_HEIGHT, CAST_MAX_WIDTH, CAST_TEXT_SUBTITLES, CastDeviceProfile,
    build_cast_device_profile, cast_content_type, cast_engine,
};
pub use engines::{device_hdr, device_reads_audio, exoplayer_engine_for, mpv_engine_for};
pub use hevc_tag::{
    AV_PLAYER_HEVC_TAGS, DeviceHevcStream, av_player_hevc_tag_condition, av_player_reads_hevc_tag, hevc_tag_unreadable,
};
pub use jellyfin_profile::{
    DeviceCodecProfile, DeviceDirectPlayProfile, DeviceProfileCondition, DeviceProfileConditionKind,
    DeviceProfileMediaType, DeviceSubtitleMethod, DeviceSubtitleProfile,
};
pub use lite::{
    ExoBufferPolicy, LITE_AUDIO_DECODE_BUDGET, LITE_DIRECT_PLAY_MAX_BITRATE, LITE_EXO_BUFFER, LitePlaybackPolicy,
    LitePlaybackTier, NORMAL_EXO_BUFFER, exo_buffer_policy, lite_converted_audio_engine, lite_playback_policy,
    mpv_option_overrides,
};
pub use media_profile::{
    DEVICE_MEDIA_PROFILE_VERSION, DecoderSizePoint, DeviceAudioCaps, DeviceDisplayCaps, DeviceHdrCaps,
    DeviceMediaProfile, DeviceMediaProfileSource, DisplayHdrTypes, PassthroughEncoding, VideoDecoderCaps,
    hardware_decoder,
};
pub use media_profile_parse::parse_device_media_profile;
pub use mobile_engine::{
    MobileEngineInput, MobileEngineSetting, MobileEngineSettings, mobile_plays_with_mpv, native_media_plausible,
};
pub use mpv_guard::{
    MPV_COPY_MAX_HEIGHT, MPV_SOFTWARE_DECODE, MpvDecoderInput, MpvDecoderVerdict, MpvHwdec, mpv_decoder_verdict,
    parse_mpv_hwdec,
};
pub use network_shortfall::{NetworkShortfall, network_shortfall};
pub use rights::{
    FULL_PLAYBACK_RIGHTS, NO_CONVERSION, PLAYBACK_REFUSALS, PlaybackRefusal, PlaybackRights, RightsSource,
    RightsStream, RightsStreamIndex, StreamConversions, is_playback_refusal, may_request_quality_tier,
    playback_refusal,
};
pub use rights_ladder::RightsQualityPreset;
pub use rights_quality::{
    exceeds_bitrate_cap, lighter_preset, offered_quality_presets, rights_cap_tier, source_total_bitrate,
};
pub use rights_query::{RightsQuery, query_param};
pub use rights_stream::stream_conversions;
pub use rights_verdict::{built_url_refusal, negotiated_refusal, rights_bitrate, upfront_refusal};
pub use screen_mode::{ScreenMode, film_frame_rate, screen_mode};
pub use verdict::{device_audio_path, device_playback_verdict, normalize_audio_codec};
pub use verdict_types::{
    DEVICE_NOTICES, DeviceAudioPath, DeviceNotice, DevicePlayMethod, DevicePlaybackInput, DevicePlaybackVerdict,
    DeviceSubtitlePath, DeviceSubtitleSource,
};
pub use video_support::{
    DeviceVideoRangeType, DeviceVideoReason, DeviceVideoSource, dolby_vision_profile, normalize_video_codec,
    source_frame_rate, transcode_max_height, video_unsupported_reason,
};

#[cfg(test)]
mod tests;

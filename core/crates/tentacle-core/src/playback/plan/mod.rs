//! Le PLAN DE FLUX : ce qu'on demande à Jellyfin quand il ne sert pas le
//! fichier tel quel — paliers, budget, copie du son, plages HDR, profils.

mod audio;
mod bitrate_keeper;
mod bitrate_measure;
#[cfg(test)]
mod bitrate_measure_tests;
mod item_bitrate;
mod params;
mod profiles;
mod stream_plan;
mod transcode_target;

pub use audio::{
    AUDIO_COPY_MAX_SHARE, AudioSource, CODEC_PARAM_MAX, ServedAudioParams, audio_codec_param, audio_conversion_reason,
    audio_copy_bitrate, kept_audio_copy_bitrate, segment_audio_codecs,
};
pub use bitrate_keeper::{
    PlaybackBitrate, PlaybackItemBitrate, bitrate_for_item, cached_bitrate_now, item_bitrate_pending, measure_bitrate,
    prime_bitrate, reset_item_bitrate,
};
pub use bitrate_measure::{
    BITRATE_CACHE_MS, BITRATE_LATENCY_PROBE_BYTES, BITRATE_MAX_BPS, BITRATE_MIN_BPS, BITRATE_TEST_SIZE_BYTES,
    BITRATE_TEST_TIMEOUT_MS, BitrateMeasureMode, BitrateMeasureRun, BitrateMeasured, BitrateSample, bitrate_route_key,
    bounded_bps, cached_bitrate,
};
pub use item_bitrate::{ItemBitrateOwner, ItemBitratePlan, REMEASURE_WAIT_MS, RemeasureOutcome, remeasured_bitrate};
pub use params::Params;
pub use profiles::{
    JELLYFIN_TS_PROFILE_AUDIO, TranscodingProfile, TranscodingProfileOptions, engine_transcoding_profiles,
};
pub use stream_plan::{StreamPlan, StreamPlanInput, StreamTier, plan_stream, segment_video_codecs};
pub use transcode_target::{
    TRANSCODE_TIERS, TranscodeTarget, TranscodeTier, audio_channels_for, codec_efficiency, frame_rate_factor,
    reserved_audio_bitrate, tier_width, transcode_target,
};

#[cfg(test)]
mod tests;

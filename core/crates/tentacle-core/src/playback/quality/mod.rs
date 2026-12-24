//! La QUALITÉ : échelle des paliers d'après la source, plafond « Auto », versions, baisse de qualité —
//! et ce qui suit un changement de qualité : le saut pendant un transcodage, le changement de source.
//!
//! Chaque règle est le portage à l'identique de sa règle TypeScript, prouvé
//! par les cas communs `core/parity/playback/quality.*.cases.json`. Les
//! fichiers `js_*` sont les primitives de JavaScript dont ces règles
//! dépendent (`localeCompare`, `Number`, `decodeURIComponent`, `toFixed`,
//! `Intl.NumberFormat`), éprouvées contre Node.

mod drop;
mod drop_text;
mod js_collate;
mod js_collate_table;
mod js_locale_tag;
mod js_math;
mod js_number_format;
mod js_number_parse;
mod js_uri;
mod ladder;
mod media_quality;
mod source;
mod source_switch;
mod transcode_seek;
mod url_params;
mod versions;

pub use drop::{
    LIMIT_TOLERANCE, QualityDrop, QualityDropCap, QualityDropInput, ServerConversion, conversion_lowers_quality,
    quality_drop, served_bitrate, served_reasons,
};
pub use drop_text::{
    QUALITY_DROP_HINT, QUALITY_DROP_NOTICE_MS, QualityDropNoticeInput, QualityDropNoticeView, QualityDropText,
    format_mbps, quality_drop_key, quality_drop_notice_due, quality_drop_notice_view, quality_drop_text,
};
pub use js_collate::js_locale_compare_numeric;
pub use js_locale_tag::is_structurally_valid_language_tag;
pub use js_math::{js_max, js_min, positive};
pub use js_number_format::{js_intl_fixed, js_to_fixed};
pub use js_number_parse::js_number_from_text;
pub use js_uri::{MalformedUri, js_decode_uri_component, js_encode_uri_component};
pub use ladder::{
    APPLY_MARGIN, RELIEF_SHARE, TRIGGER_MARGIN, best_tier_for_budget, build_quality_ladder, cap_for_bitrate,
    find_preset, is_preset_offered,
};
pub use media_quality::{
    ORIGINAL_PRESET, QualityKey, QualityPreset, SourceQuality, SourceResolution, extract_source_quality,
    format_bitrate_mbps, quality_presets, source_resolution_from_width,
};
pub use source::{
    QualityMediaItem, QualityMediaSource, QualityMediaStream, QualityTranscodeReasons, QualityVideoRange,
};
pub use source_switch::{SOURCE_SWITCH_TIMEOUT_MS, SourceSwitch, begin_source_switch, source_switch_pending};
pub use transcode_seek::{
    SEEK_LANDING_TOLERANCE_S, SEEK_SETTLE_MS, SEEK_SLOW_HINT_MS, SEEK_TIMEOUT_MS, TranscodePendingSeek,
    TranscodeSeekRequest, TranscodeSeekSample, TranscodeSeekWaitPhase, accumulate_seek, next_seek_wait_change,
    seek_due_at, seek_landed, seek_wait_phase,
};
pub use url_params::{digits_param, filled_param, raw_param, text_param};
pub use versions::{MediaVersion, MediaVersionSource, VERSION_QUERY_PARAM, media_versions, pick_media_source};

#[cfg(test)]
mod tests_drop;
#[cfg(test)]
mod tests_drop_text;
#[cfg(test)]
mod tests_ladder;
#[cfg(test)]
mod tests_media_quality;
#[cfg(test)]
mod tests_seek;
#[cfg(test)]
mod tests_versions;

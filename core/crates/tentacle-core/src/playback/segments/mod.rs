//! Les PASSAGES (intro, résumé, générique) : types, résolution, candidats au saut, enchaînement, arbitre des habillages.
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript de
//! `packages/shared/src/playback/` (et de deux fonctions d'`api-client`),
//! prouvé par les cas communs `core/parity/playback/segments.*.cases.json`.
//! `load` les CHARGE, réseau compris : du serveur Tentacle, ou de Jellyfin en direct.

mod auto_next;
mod bounds;
mod chapter_names;
mod chapters;
mod claim_guards;
mod intro_skip;
mod js_math;
mod load;
mod load_sources;
mod next_triggers;
mod overlay_arbiter;
mod overlay_frame;
mod plugins;
mod resolve;
mod settings;
mod settings_normalize;
mod skip_candidate;
mod skip_muting;
mod skip_segments;
mod tail_verdict;
mod types;
mod window;

pub use auto_next::{
    AutoNextConfig, AutoNextEffect, AutoNextInput, AutoNextPhase, AutoNextState, NEXT_COUNTDOWN_END_MARGIN_MS,
    NEXT_COUNTDOWN_MS, armed_countdown_ms, auto_next_idle, decide_auto_next, displayed_next_countdown,
};
pub use bounds::{RawSegmentBounds, SegmentBoundsByType};
pub use chapter_names::is_credits_chapter_name;
pub use chapters::{ChapterMarker, fill_from_chapters, meaningful_chapter_starts, refine_outro_with_chapters};
pub use claim_guards::{INTRO_MAX_START_RATIO, apply_claim_guards};
pub use intro_skip::{
    INTRO_SKIP_IDLE, INTRO_SKIP_START_SECONDS, IntroSkipAction, IntroSkipInput, IntroSkipState, SKIP_DELAY_DEFAULT_MS,
    SKIP_GUARD_MS, countdown_allowed, decide_intro_skip, displayed_countdown, show_skip_pill,
};
pub use js_math::{js_max, js_max_of, js_min, js_min_of, js_sort_by_number};
pub use load::{is_segment_item_id, load_playback_segments};
pub use next_triggers::{
    AutoNextEligibilityInput, auto_next_eligible, next_card_trigger_reached, next_episode_reachable,
};
pub use overlay_arbiter::{
    OverlayArbiterInput, OverlayCountdowns, OverlayDismissals, PlayerOverlay, arbitrate_overlay,
};
pub use overlay_frame::{OverlayFrameInput, build_frame_input};
pub use plugins::{
    IntroSkipperBounds, IntroSkipperDictPayload, IntroSkipperTimestampsPayload, collect_dict, collect_timestamps,
};
pub use resolve::{JellyfinMediaSegmentDto, MediaSegmentsPayload, SegmentSources, resolve_playback_segments};
pub use settings::{
    BEFORE_END_DEFAULT, BEFORE_END_MAX_RULES, BeforeEndMode, BeforeEndRule, BeforeEndTarget,
    NEXT_BEFORE_END_PERCENT_MAX, NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_SECONDS_MAX, NEXT_BEFORE_END_SECONDS_MIN,
    NEXT_COUNTDOWN_DEFAULT_MS, NEXT_COUNTDOWN_MAX_MS, NEXT_COUNTDOWN_MIN_MS, NextEpisodeSettings, NextEpisodeTrigger,
    PlaybackSettings, SEGMENT_AUTO_DELAY_DEFAULT_MS, SEGMENT_AUTO_DELAY_MAX_MS, SegmentAction, SegmentSettings,
    before_end_position_ms, default_playback_settings, resolve_before_end,
};
pub use settings_normalize::{is_segment_action, normalize_playback_settings};
pub use skip_candidate::{
    SkipAction, SkipCandidate, SkipCandidateInput, SkipLabelKey, find_skip_candidate, segment_settings_for,
};
pub use skip_muting::{
    MutedSegments, REWIND_TOLERANCE_MS, has_rewound_past_skip, is_segment_silenced, segments_rewound_into,
    segments_to_release,
};
pub use skip_segments::{RawSkipSources, SegmentTimestamps, SkipSegments, TICKS_PER_SECOND, normalize_skip_segments};
pub use tail_verdict::{TailScene, TailVerdict, apply_tail_verdict, tail_outros};
pub use types::{
    MIN_CREDIBLE_OUTRO_MS, MIN_CREDIBLE_OUTRO_RATIO, PLAYBACK_SEGMENTS_VERSION, POST_CREDITS_MIN_MS,
    POST_CREDITS_THRESHOLD_MS, PlaybackSegmentsResponse, ResolvedSegment, SEGMENT_TYPES, SegmentSource, SegmentType,
    TICKS_PER_MS, empty_playback_segments, find_segment, find_segments, is_segment_type, min_credible_outro_ms,
    parse_playback_segments_response, segment_type_of,
};
pub use window::{PlaybackPhase, WINDOW_TAIL_MS, find_active_segment, is_in_segment_window, playback_phase};

#[cfg(test)]
mod tests;

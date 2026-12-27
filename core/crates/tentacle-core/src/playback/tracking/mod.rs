//! Le SUIVI de lecture : rapports à Jellyfin, seuils « vu », reprise, épisode suivant.
//!
//! Chaque fichier est le portage à l'identique de sa règle TypeScript, prouvé
//! par les cas communs `core/parity/playback/tracking.*.cases.json` :
//! - `stop_projection` : ce que Jellyfin écrira à l'arrêt ;
//! - `watch_state` : vu, en cours, l'épisode suivant (`episode_code` : son code) ;
//! - `detail` : la reprise et l'heure de fin d'une fiche ;
//! - `season_selection` : la saison à ouvrir ;
//! - `reports` : l'état d'une lecture, ses bords (pause, reprise, saut) ;
//!   `session_bodies` : les corps postés à Jellyfin ;
//! - `outbox` : la file persistée des rapports ; `outbox_flush` : son vidage ;
//! - `reporter` : le rapporteur TENU par le cœur — ces règles, plus le réseau,
//!   le battement et le stockage de l'app ;
//! - `cold_start` : où rouvrir l'app après une terminaison en pleine lecture
//!   (`cold_start_resume` : la reprise de la série) ; `app_presence` : ce que
//!   fait le lecteur quand l'app est masquée ou quittée ;
//! - `resume_over_played` : « vu » ET une reprise, la contradiction à défaire ;
//! - `items` : ce que les règles lisent d'un titre ; `js_date` : `Date.parse` ;
//!   `js_json` : un nombre écrit comme `JSON.stringify`.

mod app_presence;
mod cold_start;
mod cold_start_resume;
mod detail;
mod episode_code;
mod items;
mod js_date;
pub mod js_json;
mod outbox;
mod outbox_flush;
pub mod reporter;
mod reports;
mod resume_over_played;
mod season_selection;
mod session_bodies;
mod stop_projection;
mod watch_state;

pub use app_presence::{AppPresence, PresenceReport, PresenceStep, presence_of, presence_step};
pub use cold_start::{
    COLD_START_FRESH_MS, ColdStartDetail, ColdStartLanding, PLAYBACK_MARKER_KEY, PlaybackMarker, PlaybackMarkerPhase,
    PlaybackOwner, cold_start_detail_id, cold_start_landing, playback_marker_json, read_playback_marker,
    should_clear_playback_marker,
};
pub use cold_start_resume::{ColdStartSeriesStop, series_resume_after_stop};
pub use detail::{ResumeState, minutes_to_go, playback_ends_at, resume_state};
pub use episode_code::{EpisodeCodeStyle, format_episode_code};
pub use items::{TrackingItem, TrackingUserData};
pub use js_date::{js_date_parse, js_time_clip};
pub use js_json::{serialize_js_number, serialize_js_number_option};
pub use outbox::{
    LIVE_NOTE_MS, OUTBOX_KEY, OUTBOX_MAX_AGE_MS, OUTBOX_MAX_ATTEMPTS, OutboxEntry, OutboxKind, OutboxOwner,
    PlaybackOutbox,
};
pub use outbox_flush::{OutboxFlush, OutboxFlushResult, OutboxFlushStep, OutboxLastPlayed};
pub use reporter::{
    TrackingDescribeOutcome, TrackingPlaybackProps, TrackingReporter, TrackingSeekOutcome, TrackingStartOutcome,
    TrackingStopOutcome,
};
pub use reports::{
    SEEK_JUMP_SECONDS, TrackingChannelEdge, TrackingPlayMethod, TrackingPlaybackEvent, TrackingPlaybackState,
    TrackingPositionUpdate, TrackingReporterState, TrackingStoppedBody, apply_position, channel_edge, is_seek_jump,
    safe_position_ticks, state_from_refs, stopped_body,
};
pub use resume_over_played::{played_but_resumable, user_data_path};
pub use season_selection::{
    SeasonSelectionInput, TrackingSeasonSelection, adjacent_season_ids, resolve_season_selection,
};
pub use session_bodies::{
    REPORT_INTERVAL_MS, TrackingProgressBody, TrackingStartBody, play_method, progress_body, start_body, start_position,
};
pub use stop_projection::{
    RESUME_RULES, ResumeRules, TrackingServerVerdict, TrackingStopInput, TrackingStopMark, TrackingStopProjection,
    TrackingUserDataPatch, judge_server_user_data, project_stop, projection_patch, stop_worth_defending,
};
pub use watch_state::{
    TrackingNextEpisodeResult, TrackingSeriesPlayTarget, TrackingWatchStatus, format_position, get_next_episode,
    get_next_episode_label, get_progress_percent, get_watch_status, series_play_target,
};

#[cfg(test)]
mod cold_start_tests;
#[cfg(test)]
mod detail_tests;
#[cfg(test)]
mod outbox_replay_tests;
#[cfg(test)]
mod outbox_tests;
#[cfg(test)]
mod reports_tests;
#[cfg(test)]
mod stop_projection_tests;
#[cfg(test)]
mod watch_state_tests;

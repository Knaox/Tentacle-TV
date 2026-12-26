//! La REPRISE après incident : panne de Jellyfin, flux perdu, démarrage lent, erreurs du lecteur.
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript, prouvé
//! par les cas communs de `core/parity/playback/recovery.*.cases.json` :
//! - `jellyfin_return`, `outage_copy` : le retour de Jellyfin et les mots du
//!   bandeau (shared `player/`) ;
//! - `jellyfin_health`, `outage_view`, `outage_notice`, `outage_gate` : l'état
//!   de Jellyfin dit par le serveur, ce qu'un lecteur en fait, son message,
//!   et le portillon de ses erreurs (api-client) ;
//! - `outage_scope` : qui la panne concerne — jamais un fichier gardé sur l'appareil (règle du
//!   moteur, sans pendant TypeScript : K-1 de la vague 4K) ;
//! - `playback_recovery` (types dans `recovery_types`), `network_shortfall`,
//!   `server_outage`, `producer_death`, `segment_timeout`, `startup_wait`,
//!   `start_gate`, `item_fallback`, `player_errors`, `prefetch_volume` : la
//!   reprise des téléviseurs (tv-core `player/`) ;
//! - `playback_diagnosis` (types dans `diagnosis_types`) : la part pure du
//!   diagnostic d'un échec de lecture (shared `problems/`).
//!
//! `js_math` et `js_text` : les primitives de JavaScript dont ces règles
//! dépendent (`Math.max`, `\b`, le drapeau `i`).

mod diagnosis_types;
mod engine_errors;
mod gate_keeper;
mod item_fallback;
mod jellyfin_health;
mod jellyfin_return;
mod js_math;
mod js_text;
mod network_shortfall;
mod outage_copy;
mod outage_gate;
#[cfg(test)]
mod outage_gate_bench;
#[cfg(test)]
mod outage_gate_tests;
mod outage_notice;
mod outage_scope;
mod outage_view;
#[cfg(test)]
pub(crate) mod parity_json;
mod playback_diagnosis;
#[cfg(test)]
mod playback_diagnosis_tests;
mod playback_recovery;
#[cfg(test)]
mod playback_recovery_tests;
mod player_errors;
mod prefetch_volume;
#[cfg(test)]
mod prefetch_volume_tests;
mod producer_death;
mod recovery_types;
mod segment_timeout;
mod server_outage;
mod start_gate;
mod startup_wait;

pub use diagnosis_types::{
    DiagnosisQualityPreset, PlaybackCollectedFailure, PlaybackEngineFailure, PlaybackFailure, PlaybackFailureKind,
    PlaybackFailureMarker, PlaybackFailureTarget, PlaybackProblemFacts, PlaybackRawProblem, PlaybackVersionSource,
};
pub use engine_errors::{mpv_failure, status_from_text, system_player_failure};
pub use gate_keeper::{
    PlaybackOutageGateStep, PlaybackOutageGates, REFUSAL_OUTAGE_GATE_UNKNOWN, close_outage_gate, open_outage_gate,
    outage_gate_health, outage_gate_notice, outage_gate_notice_done, outage_gate_recovered, outage_gate_report,
    outage_gate_stalled, outage_gate_stream_checked,
};
pub use item_fallback::{
    FallbackItem, FallbackSource, FallbackStream, ITEM_FALLBACK_AFTER_MS, ItemFallbackPlan, is_playable_item,
    item_fallback_plan, needs_item_fallback,
};
pub use jellyfin_health::PlaybackJellyfinHealth;
pub use jellyfin_return::{
    JellyfinReturnAction, JellyfinReturnInput, MpvStreamLostInput, PREMATURE_EOF_MARGIN_S, RETURN_STALL_MS,
    RETURN_WATCH_MS, ReturnStallInput, decide_jellyfin_return, mpv_stream_lost, return_stall_deadline,
    within_return_watch,
};
pub use js_math::{js_max, js_min, js_positive};
pub use js_text::{contains_before_boundary, contains_ignore_case, contains_whole_word, is_word_byte, negative_codes};
pub use network_shortfall::{NetworkShortfall, network_shortfall};
pub use outage_copy::{
    JellyfinOutageCopy, LONG_OUTAGE_NOTICE_MS, OUTAGE_NOTICE_MS, PlaybackJellyfinHealthState, jellyfin_outage_copy,
    outage_notice_duration_ms, outage_notice_occasion,
};
pub use outage_gate::{
    OutageGate, OutageGateAction, OutageGateOutcome, OutageReopenReason, OutageReturnCheck, outage_gate_log_line,
};
pub use outage_notice::{OutageNoticeModel, outage_notice_of};
pub use outage_scope::{PlaybackOrigin, outage_gate_state_for, outage_reaches, outage_view_for};
pub use outage_view::{
    LONG_OUTAGE_MS, PlaybackOutagePhase, PlaybackOutageView, RECOVERY_GRACE_MS, outage_view, veil_yields_to_player,
};
pub use playback_diagnosis::{
    PLAYER_FAULTS, collect_playback_failure, is_player_fault, lower_quality_tier, next_version_id, raw_from_error,
    transcode_allowed_of,
};
pub use playback_recovery::{
    IDLE_PROBE_EVERY_MS, MAX_VAIN_RESTARTS, NO_PROGRESS_MS, NUDGE_AFTER_MS, PROBE_EVERY_MS, RESTART_COOLDOWN_MS,
    SLOW_RESTART_AFTER_MS, STALL_GRACE_MS, STARVING_PROBE_MS, decide_recovery, nudge,
};
pub use player_errors::{
    AUDIO_RETRY_DELAYS_MS, AUDIO_TRANSIENT_ERROR, AvPlayerErrorKind, audio_retry_delay, classify_av_player_error,
    is_audio_transient_error,
};
pub use prefetch_volume::{
    BufferedEndInput, LoadedRange, PREFETCH_VOLUME, PrefetchFloorSec, PrefetchStreamSize, PrefetchVolume,
    PrismPrefetch, av_player_forward_buffer_sec, buffered_end, prism_prefetch, stream_byte_rate,
};
pub use producer_death::{
    ProducerAction, ProducerCheckInput, ProducerDeath, ProducerDeathInput, ProducerStatus, SAME_PLACE_S,
    decide_producer_death, should_check_producer,
};
pub use recovery_types::{
    RecoveryCause, RecoveryCulprit, RecoveryDecision, RecoveryHealth, RecoveryInput, RecoveryPhase,
};
pub use segment_timeout::is_segment_timeout;
pub use server_outage::{
    RETURN_RESTART_SKIP_MS, RecoverySourceProbe, ReturnRestartInput, restart_on_jellyfin_return, server_outage_probe,
};
pub use start_gate::{START_GATE_FALLBACK_MS, StartGateState, holds_start, start_gate_open};
pub use startup_wait::{
    STARTUP_HINT_AFTER_MS, STARTUP_PROBE_EVERY_MS, StartupWaitDecision, StartupWaitHint, StartupWaitInput,
    decide_startup_wait,
};

//! « Vous regardez encore ? » : la session, ses choix, l'essai.
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript, prouvé
//! par les cas communs de `core/parity/playback/stillWatching.*.cases.json` :
//! - `settings`, `choices`, `session` : le réglage du compte, ses choix dits
//!   en mots, le minuteur (shared `playback/`) ;
//! - `store` : la copie locale du réglage et sa relecture — le stockage et le
//!   réseau restent à l'appelant (shared) ;
//! - `trial` : « Essayer », la question avancée une fois (shared) ;
//! - `trial_store`, `resync` : l'essai en attente de sa lecture, et quand
//!   relire le compte (api-client `playback/`) ;
//! - `presence` : les cadences du lecteur (battement, reprise d'un enchaînement, pointeur).

mod choices;
mod keeper;
mod presence;
mod resync;
mod session;
#[cfg(test)]
mod session_tests;
mod settings;
mod store;
#[cfg(test)]
mod store_tests;
mod trial;
mod trial_keeper;
mod trial_store;
#[cfg(test)]
mod trial_store_tests;

pub use choices::{
    StillWatchingChoice, StillWatchingChoiceLabel, still_watching_after_choices, still_watching_after_label,
    still_watching_countdown_choices, still_watching_countdown_label,
};
pub use keeper::{
    PlaybackStillWatching, PlaybackStillWatchingView, PlaybackStillWatchingWrite, rehydrate_still_watching,
    set_still_watching, still_watching_settings, sync_still_watching,
};
pub use presence::{
    STILL_WATCHING_POINTER_THROTTLE_MS, STILL_WATCHING_REENTRY_RESET_MS, STILL_WATCHING_TICK_MS,
    still_watching_move_counts, still_watching_reentry,
};
pub use resync::{STILL_WATCHING_RESYNC_MIN_INTERVAL_MS, should_resync_still_watching};
pub use session::{
    STILL_WATCHING_MAX_TICK_GAP_MS, STILL_WATCHING_PAUSE_GRACE_MS, StillWatchingPhase, StillWatchingSession,
    StillWatchingTickInput, initial_still_watching_session, still_watching_activity, still_watching_continue,
    still_watching_needs_pause, still_watching_pause_now, still_watching_remaining_ms, still_watching_tick,
};
pub use settings::{
    DEFAULT_STILL_WATCHING_SETTINGS, STILL_WATCHING_AFTER_CHOICES_MS, STILL_WATCHING_AFTER_DEFAULT_MS,
    STILL_WATCHING_AFTER_MAX_MS, STILL_WATCHING_AFTER_MIN_MS, STILL_WATCHING_COUNTDOWN_CHOICES_MS,
    STILL_WATCHING_COUNTDOWN_DEFAULT_MS, STILL_WATCHING_COUNTDOWN_MAX_MS, STILL_WATCHING_COUNTDOWN_MIN_MS,
    StillWatchingSettings, StillWatchingSettingsResponse, normalize_still_watching_settings,
};
pub use store::{
    STILL_WATCHING_CACHE_KEY, StillWatchingResyncStep, StillWatchingSetOutcome, StillWatchingSnapshot,
    StillWatchingStore, read_still_watching_cache, still_watching_cache_json,
};
pub use trial::{
    STILL_WATCHING_TRIAL_AFTER_MS, STILL_WATCHING_TRIAL_TTL_MS, StillWatchingTrial, arm_still_watching_trial,
    still_watching_trial_live, still_watching_trial_remaining_ms, with_still_watching_trial,
};
pub use trial_keeper::{
    PlaybackStillWatchingBeat, PlaybackStillWatchingTrialSeat, PlaybackStillWatchingTrialView,
    arm_still_watching_trial_now, cancel_still_watching_trial, still_watching_beat, still_watching_trial,
};
pub use trial_store::{StillWatchingTrialOutcome, StillWatchingTrialStore};

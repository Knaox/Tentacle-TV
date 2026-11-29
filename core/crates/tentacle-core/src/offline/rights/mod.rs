//! Les DROITS du hors ligne : il appartient au COMPTE DE L'APPAREIL, jamais au profil ouvert.
//!
//! Portage à l'identique de `packages/offline-core/src/rights/`, prouvé par
//! la parité (`core/parity/offline/rights.*.cases.json`).

mod keep_right_memory;
mod offline_hidden;
mod offline_owner;
mod picker_unreachable;
mod session_store;

pub use keep_right_memory::{OFFLINE_KEEP_RIGHT_KEY, last_keep_right, remember_keep_right};
pub use offline_hidden::{
    OFFLINE_HIDDEN_SETTING_KEY, OfflineHiddenMap, OfflineVisibilityVerdict, apply_offline_verdict, is_offline_hidden,
    parse_offline_hidden, same_offline_hidden, without_offline_hidden,
};
pub use offline_owner::{
    OfflineKeepAbilities, OfflineKeepAbilitiesState, OfflineKeepRight, OfflineOwner, OfflineSessionFallback,
    OfflineSessionFallbackInput, OfflineSurface, OfflineSurfaceInput, is_profile_session_in, keep_right_of,
    offline_owner_of, offline_session_fallback, offline_surface_of,
};
pub use picker_unreachable::{OfflinePickerUnreachableExits, OfflinePickerUnreachableInput, picker_unreachable_exits};
pub use session_store::{
    OFFLINE_ACCOUNT_SESSION_KEY, OFFLINE_PROFILE_SESSION_KEY, OFFLINE_TOKEN_KEY, OFFLINE_USER_KEY,
    OfflineProfileMarkerState, OfflineSessionStorage, account_token_in, account_user_id_in, profile_marker_state_in,
    stored_user_id_of,
};

#[cfg(test)]
mod tests;

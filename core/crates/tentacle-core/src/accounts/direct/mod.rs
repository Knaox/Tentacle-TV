//! LE MODE DIRECT — plusieurs comptes Jellyfin mémorisés sur l'appareil,
//! « Qui regarde ? » entre eux, et un code PIN LOCAL. Sans serveur Tentacle :
//! tout se décide ICI, sur l'appareil, avec le jeton de chaque UTILISATEUR.
//!
//! Les règles sont pures (le document entre, le document suivant sort avec ses
//! effets) ; `door` les applique : le document dans le stockage de l'app, le
//! secret de chaque compte au coffre, le compte choisi installé en session.

mod account_client;
mod door;
mod door_actions;
#[cfg(test)]
mod door_restart_tests;
#[cfg(test)]
mod door_servers_tests;
#[cfg(test)]
pub(crate) mod door_tests;
mod family_tiles;
mod for_session;
mod forget_all;
mod hints;
mod jellyfin_prefs;
mod local_pin;
mod model;
mod opened_here;
pub mod people;
#[cfg(test)]
mod photo_tests;
mod picker;
pub mod pin_sync;
#[cfg(test)]
mod pin_sync_tests;
#[cfg(test)]
mod pin_tests;
#[cfg(test)]
mod prefs_tests;
mod remembering;
mod roster;
mod scrypt_pin;
mod servers;
#[cfg(test)]
mod servers_tests;
mod session_link;
#[cfg(test)]
mod tests;

pub use account_client::{account_client, account_drawer, write_account_doc};
pub use door::{
    DirectAccountsIntent, DirectAccountsState, DirectSignInPrompt, REFUSAL_LOCAL_PIN_UNAVAILABLE, handle_direct,
};
pub(crate) use door_actions::sign_out_active;
pub use for_session::{
    account_signed_out, current_changed, known_servers, remember_current, server_seen, session_opened, session_restored,
};
pub use hints::{HintRefusal, checked_hint, direct_hints, direct_set_hint};
pub use jellyfin_prefs::{
    ACCOUNT_PREFS_CLIENT, ACCOUNT_PREFS_ID, ACCOUNT_PREFS_PATH, ACCOUNT_PREFS_PREFIX, account_pref_write_body,
    is_pref_document_name, read_account_pref,
};
pub use local_pin::{LocalPinChange, PinHasher, check_local_pin, set_local_pin};
pub use model::{
    AccountRef, AccountStay, DEVICE_ACCOUNTS_KEY, DEVICE_ACCOUNTS_VERSION, DeviceAccount, DeviceAccounts, KnownServer,
    LocalPin, account_key, account_token_vault_key, read_device_accounts, write_device_accounts,
};
pub use picker::{
    AccountOpening, DirectLaunch, DirectPicker, DirectProfile, direct_launch, direct_launch_with, direct_picker,
    direct_picker_with, open_account, profile_photo_url,
};
pub use roster::{
    AccountEffect, AccountsChange, SignedIn, forget_account, leave_account, refresh_account, remember_account,
    sign_out_account,
};
pub(crate) use scrypt_pin::base64_encode;
pub use scrypt_pin::{ScryptPinHasher, seal_with_salt, verify_pin_hash};
pub use servers::{DirectServer, ServerSeen, direct_servers, forget_server, note_server};
pub use session_link::{AccountSecret, REFUSAL_DIRECT_ONLY, adopt, drop_secret, keep_secret, read_secret};

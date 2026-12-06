//! Domaine `accounts` : comptes, réglages, préférences, avatars, rail.

pub use tentacle_core::accounts::{AccountsAnswer, AccountsEvent, AccountsIntent};
// La galerie des avatars et la photo du compte (C-29).
pub use tentacle_core::accounts::avatars::{
    AvatarCharacter, AvatarInviteContext, AvatarPhoto, AvatarTroupe, AvatarsAnswer, AvatarsIntent,
};
// ── comptes : le mode direct, la portée des réglages, les réglages ici.
// « Jumeler » tel qu'il se présente : « Jumeler la TV » (serveur) ou « Connexion rapide » (Jellyfin, F-19).
pub use tentacle_core::accounts::direct::DirectAccountsIntent;
pub use tentacle_core::accounts::direct::{AccountRef, DirectAccountsState, DirectLaunch, DirectProfile};
pub use tentacle_core::accounts::pair_entry::{
    PairEntry, PairEntryKind, pair_entry, pair_entry_with, quick_connect_outcome_key,
};
pub use tentacle_core::accounts::settings_catalog::{SettingsI18nRef, WideSettingEntry, WideSettingsView};
pub use tentacle_core::accounts::{
    AccountPrefValue, AccountPrefsAnswer, AccountPrefsIntent, DeviceSettingsFacts, DirectAccountsAnswer, SettingScope,
    SettingsHere, SettingsHereAnswer, SettingsHereIntent, ShownScope,
};
// ── comptes : « Jumeler une TV » sans serveur (le code Quick Connect de la TV, approuvé).
pub use tentacle_core::accounts::settings_catalog::WideSettingsSearchHit;
pub use tentacle_core::accounts::{
    AdminPairedDevice, ApproveCodeAnswer, ApproveCodeIntent, ApproveOutcome, PairTvOutcome, ProvisioningOutcome,
    ProvisioningState,
};
// ── comptes : avant la connexion, « Mot de passe oublié ? » et « Créer un compte ».
pub use tentacle_core::accounts::signup::{SignupAnswer, SignupIntent};
// ── comptes : les réglages de lecture de l'écran des réglages (mode, passages, fin d'épisode).
pub use tentacle_core::accounts::playback_prefs::{
    PlaybackPrefsAnswer, PlaybackPrefsIntent, PlaybackPrefsView, PlaybackPreset,
};
// ── comptes : Compte et sécurité (mot de passe, suppression du compte).
pub use tentacle_core::accounts::account_actions::{
    AccountActionAnswer, AccountActionIntent, LinkedAccounts, PairedDevice,
};
pub use tentacle_core::accounts::library_prefs::{
    LibraryPreference, LibraryPrefsAnswer, LibraryPrefsIntent, LibraryPrefsSyncReport, TrackLibrary,
};
// ── comptes : l'éditeur des rangées de l'accueil.
pub use tentacle_core::accounts::home_rows::{HomeRowEntry, HomeRowsAnswer, HomeRowsIntent};
pub use tentacle_core::library::home::layout::HomeRowDescriptor;
// L'économie de données : le réglage de l'appareil et ce qu'il vaut (H-10).
pub use tentacle_core::accounts::settings_catalog::data_saver::{DATA_SAVER_STORAGE_KEY, resolve_data_saver};

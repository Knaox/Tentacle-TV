//! LES COMPTES — axe 4 : plusieurs comptes sur l'appareil, « Qui regarde ? », code PIN, préférences du compte.
//!
//! - `direct` : le mode DIRECT, sans serveur Tentacle — les comptes Jellyfin
//!   mémorisés sur l'appareil, « Qui regarde ? » entre eux, le code PIN local ;
//! - `prefs` : les préférences du compte, UNE mécanique pour tous les domaines —
//!   un document par son nom, chez le serveur Tentacle ou chez Jellyfin ;
//! - `hints` : les rappels que le compte masque « pour de bon » (les deux modes) ;
//! - `access` : l'accès du compte — désactivé, ou hors de ses plages horaires ;
//! - `avatars` : la troupe dessinée et l'invitation unique à en choisir un ;
//! - `rail` : le rail PAR PROFIL des TV et sa préconfiguration (local à l'appareil) ;
//! - `settings_catalog` : le catalogue des réglages (mobile et web étroit, web large et bureau) ;
//! - `handheld` : « Moi » et les réglages du téléphone et de la tablette, une demande par page ;
//! - `user_rights` : les droits d'un compte (contrat, routes, validation d'un correctif).

pub mod access;
pub mod account_actions;
pub mod approve_code;
pub mod avatars;
pub(crate) mod device_prefs;
#[cfg(test)]
mod device_prefs_tests;
pub mod direct;
#[cfg(test)]
mod door_tests;
mod features;
pub mod handheld;
pub mod hints;
#[cfg(test)]
mod hints_tests;
mod home_extension_titles;
pub mod home_rows;
pub mod js_object;
pub mod library_prefs;
#[cfg(test)]
mod library_prefs_tests;
#[cfg(test)]
mod linked_tests;
pub mod pair_admin;
pub mod pair_entry;
pub mod pair_server;
pub mod playback_prefs;
pub mod pref_shapes;
#[cfg(test)]
mod pref_shapes_tests;
pub mod prefs;
mod prefs_door;
mod prefs_hints;
pub(crate) mod prefs_lock;
#[cfg(test)]
mod prefs_tests;
pub mod rail;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod settings_abilities;
pub mod settings_catalog;
pub mod settings_here;
pub mod settings_scope;
#[cfg(test)]
mod settings_scope_tests;
pub mod signup;
pub mod user_rights;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
pub use access::{AccessAnswer, AccessIntent, AccountAccessPage};
pub use approve_code::{ApproveCodeAnswer, ApproveCodeIntent, ApproveOutcome, approve_code};
pub use avatars::{AvatarsAnswer, AvatarsIntent};
use direct::{DirectAccountsIntent, DirectAccountsState, ScryptPinHasher, handle_direct};
pub use features::{ACCOUNT_PREFERENCES, FEATURES};
pub use pair_admin::{AdminPairedDevice, ProvisioningOutcome, ProvisioningState};
pub use pair_server::PairTvOutcome;
pub use pref_shapes::{PrefShape, REFUSAL_PREF_INVALID, read_shaped_pref, write_shaped_pref};
pub use prefs::{ACCOUNT_PREF_DOCUMENTS, PrefDocument, clear_pref_document, read_pref_document, write_pref_document};
pub use prefs_door::{AccountPrefValue, AccountPrefsAnswer, AccountPrefsIntent, REFUSAL_PREF_DOCUMENT_UNKNOWN};
pub use prefs_hints::{account_hints, set_account_hint};
pub(crate) use prefs_lock::home_layout_turn;
pub use rail::{RailAnswer, RailIntent};
pub use settings_catalog::{SettingsCatalogAnswer, SettingsCatalogIntent};
pub use settings_here::{DeviceSettingsFacts, SettingsHere, settings_here, settings_here_search};
pub use settings_scope::{SettingScope, SettingScopesIntent, ShownScope, setting_scopes};
pub use user_rights::{UserRightsAnswer, UserRightsIntent};

/// Ce qu'un client demande à ce domaine.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum AccountsIntent {
    /// Le mode direct (`directState`, `directRemember`, `directOpen`…).
    Direct(DirectAccountsIntent),
    /// Les préférences du compte (`hints`, `setHint`, `prefRead`, `prefWrite`).
    Prefs(AccountPrefsIntent),
    /// Le rail par profil des TV (`rail`, `railSetup`, `railSetupLayout`, `railSetupTargets`).
    Rail(RailIntent),
    /// Les avatars (`avatars`, `avatarInvite`, `avatarInviteSubject`, `avatarInvited`, `avatarInviteRound`).
    Avatars(AvatarsIntent),
    /// L'accès du compte (`accessOf`, `accessView`, `accessRefusal`, `accessPage`).
    Access(AccessIntent),
    /// Les droits d'un compte (`userRights`, `userRightsPath`, `userRightsParse`, `userRightsAgainstOptions`, `userRightsSelfLockout`).
    Rights(UserRightsIntent),
    /// Le catalogue des réglages (`settingsCatalog`, `settingsView`, `wideSettingsCatalog`, `wideSettingsView`,
    /// `wideSettingsSearch`, `wideSettingPath`).
    Settings(SettingsCatalogIntent),
    /// La portée RÉELLE des réglages, ici et maintenant (`settingScopes`).
    Scopes(SettingScopesIntent),
    /// Les réglages tels que cet écran doit les montrer (`settingsHere`).
    Here(SettingsHereIntent),
    /// Sans serveur : approuver le code Quick Connect d'une TV (`approveCode`).
    Approve(ApproveCodeIntent),
    /// Avant la connexion : « Mot de passe oublié ? », « Créer un compte » (`passwordResetRequest`, `register`).
    Signup(signup::SignupIntent),
    /// Les réglages de lecture de l'écran des réglages (`playbackPrefs`, `playbackPreset`, `playbackWrite`).
    Playback(playback_prefs::PlaybackPrefsIntent),
    /// Compte et sécurité : changer le mot de passe, supprimer son compte.
    Action(account_actions::AccountActionIntent),
    /// L'éditeur des rangées de l'accueil (`homeRowsEditor`, `homeRowsSave`).
    HomeRows(home_rows::HomeRowsIntent),
    /// Les langues par bibliothèque (`libraryPrefs`, `libraryPrefSet`, `libraryPrefReset`).
    LibraryPrefs(library_prefs::LibraryPrefsIntent),
    /// « Moi » et les réglages d'une app de poche (`handheldHere`, `handheldPlayback`, `deviceSettings`…).
    Handheld(handheld::HandheldIntent),
    /// Les règles des écrans (`pairEntry`, `quickConnectOutcome`, `dataSaver`).
    Screen(screen_door::AccountsScreenIntent),
}

/// Les réglages ici : la plateforme dit ce qu'elle seule sait.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum SettingsHereIntent {
    SettingsHere {
        #[serde(default)]
        facts: DeviceSettingsFacts,
    },
    /// La recherche des réglages, bornée à ce qui existe ici. `texts` : les
    /// textes du catalogue dans la langue de l'interface, par « espace:clé ».
    SettingsHereSearch {
        #[serde(default)]
        facts: DeviceSettingsFacts,
        query: String,
        #[serde(default)]
        texts: std::collections::BTreeMap<String, String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum SettingsHereAnswer {
    SettingsHere(Box<SettingsHere>),
    SettingsHereSearch(Vec<settings_catalog::WideSettingsSearchHit>),
}

/// Ce que le mode direct répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DirectAccountsAnswer {
    DirectState(Box<DirectAccountsState>),
    DirectRemember(Box<DirectAccountsState>),
    DirectRefresh(Box<DirectAccountsState>),
    DirectForget(Box<DirectAccountsState>),
    DirectSignOut(Box<DirectAccountsState>),
    DirectForgetServer(Box<DirectAccountsState>),
    DirectForgetAll(Box<DirectAccountsState>),
    DirectLeave(Box<DirectAccountsState>),
    DirectSetStay(Box<DirectAccountsState>),
    DirectOpen(Box<DirectAccountsState>),
    DirectSetPin(Box<DirectAccountsState>),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum AccountsAnswer {
    Direct(DirectAccountsAnswer),
    Prefs(AccountPrefsAnswer),
    Rail(RailAnswer),
    Avatars(AvatarsAnswer),
    Access(AccessAnswer),
    Rights(UserRightsAnswer),
    Settings(SettingsCatalogAnswer),
    Scopes(SettingScopesAnswer),
    Here(SettingsHereAnswer),
    Approve(ApproveCodeAnswer),
    Signup(signup::SignupAnswer),
    Playback(playback_prefs::PlaybackPrefsAnswer),
    Action(account_actions::AccountActionAnswer),
    HomeRows(home_rows::HomeRowsAnswer),
    LibraryPrefs(library_prefs::LibraryPrefsAnswer),
    Handheld(handheld::HandheldAnswer),
    Screen(screen_door::AccountsScreenAnswer),
}

/// La portée réelle de chaque réglage demandé.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum SettingScopesAnswer {
    SettingScopes(std::collections::BTreeMap<String, SettingScope>),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum AccountsEvent {
    /// Le compte de la session est bloqué (désactivé, hors de ses heures) ou sa session est morte : sa page remplace l'app.
    /// `null` : il a retrouvé l'accès, ou ce n'est plus lui.
    Access { page: Option<AccountAccessPage> },
}

/// Un geste du mode direct, demandé par un autre domaine du moteur (« Qui regarde ? ») : la même
/// empreinte des codes PIN locaux que par la porte — scrypt, sel tiré du hasard de l'hôte.
pub(crate) async fn ask_direct(
    context: &CoreContext,
    intent: DirectAccountsIntent,
) -> Result<DirectAccountsState, Refusal> {
    let hasher = ScryptPinHasher::new(context.random.clone());
    handle_direct(context, intent, Some(&hasher)).await
}

pub async fn handle(context: &CoreContext, intent: AccountsIntent) -> Result<AccountsAnswer, Refusal> {
    let now = context.now_ms();
    match intent {
        AccountsIntent::Direct(intent) => {
            let wrap: fn(Box<DirectAccountsState>) -> DirectAccountsAnswer = match intent {
                DirectAccountsIntent::DirectState => DirectAccountsAnswer::DirectState,
                DirectAccountsIntent::DirectRemember { .. } => DirectAccountsAnswer::DirectRemember,
                DirectAccountsIntent::DirectRefresh => DirectAccountsAnswer::DirectRefresh,
                DirectAccountsIntent::DirectForget { .. } => DirectAccountsAnswer::DirectForget,
                DirectAccountsIntent::DirectSignOut { .. } => DirectAccountsAnswer::DirectSignOut,
                DirectAccountsIntent::DirectForgetServer { .. } => DirectAccountsAnswer::DirectForgetServer,
                DirectAccountsIntent::DirectForgetAll => DirectAccountsAnswer::DirectForgetAll,
                DirectAccountsIntent::DirectLeave => DirectAccountsAnswer::DirectLeave,
                DirectAccountsIntent::DirectSetStay { .. } => DirectAccountsAnswer::DirectSetStay,
                DirectAccountsIntent::DirectOpen { .. } => DirectAccountsAnswer::DirectOpen,
                DirectAccountsIntent::DirectSetPin { .. } => DirectAccountsAnswer::DirectSetPin,
            };
            let state = ask_direct(context, intent).await?;
            Ok(AccountsAnswer::Direct(wrap(Box::new(state))))
        }
        AccountsIntent::Prefs(intent) => Ok(AccountsAnswer::Prefs(prefs_door::handle_prefs(context, intent).await?)),
        AccountsIntent::Rail(intent) => Ok(AccountsAnswer::Rail(rail::handle_rail(context, intent).await?)),
        AccountsIntent::Avatars(intent) => Ok(AccountsAnswer::Avatars(avatars::handle_avatars(context, intent).await?)),
        AccountsIntent::Access(intent) => Ok(AccountsAnswer::Access(access::handle_access(context, intent).await)),
        AccountsIntent::Rights(intent) => Ok(AccountsAnswer::Rights(user_rights::handle_user_rights(intent, now)?)),
        AccountsIntent::Settings(intent) => Ok(AccountsAnswer::Settings(settings_catalog::handle_settings_catalog(
            intent,
        ))),
        AccountsIntent::Scopes(SettingScopesIntent::SettingScopes { ids }) => Ok(AccountsAnswer::Scopes(
            SettingScopesAnswer::SettingScopes(setting_scopes(context, ids).await?),
        )),
        AccountsIntent::Here(SettingsHereIntent::SettingsHere { facts }) => Ok(AccountsAnswer::Here(
            SettingsHereAnswer::SettingsHere(Box::new(settings_here(context, &facts).await?)),
        )),
        AccountsIntent::Here(SettingsHereIntent::SettingsHereSearch { facts, query, texts }) => {
            let hits = settings_here_search(context, &facts, &query, &texts).await?;
            Ok(AccountsAnswer::Here(SettingsHereAnswer::SettingsHereSearch(hits)))
        }
        AccountsIntent::Approve(intent) => Ok(AccountsAnswer::Approve(
            approve_code::handle_approve(context, intent).await?,
        )),
        AccountsIntent::Signup(intent) => Ok(AccountsAnswer::Signup(signup::handle_signup(context, intent).await?)),
        AccountsIntent::HomeRows(intent) => Ok(AccountsAnswer::HomeRows(
            home_rows::handle_home_rows(context, intent).await?,
        )),
        AccountsIntent::LibraryPrefs(intent) => Ok(AccountsAnswer::LibraryPrefs(
            library_prefs::handle_library_prefs(context, intent).await?,
        )),
        AccountsIntent::Action(intent) => Ok(AccountsAnswer::Action(
            account_actions::handle_account_action(context, intent).await?,
        )),
        AccountsIntent::Playback(intent) => Ok(AccountsAnswer::Playback(
            playback_prefs::handle_playback_prefs(context, intent).await?,
        )),
        AccountsIntent::Handheld(intent) => Ok(AccountsAnswer::Handheld(handheld::handle(context, intent).await?)),
        AccountsIntent::Screen(intent) => Ok(AccountsAnswer::Screen(screen_door::handle(context, intent).await?)),
    }
}

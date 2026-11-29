//! Les comptes Jellyfin MÉMORISÉS sur l'appareil — le mode DIRECT (sans
//! serveur Tentacle). Le document que l'hôte garde, et sa lecture tolérante.
//!
//! - Le document vit sous la clé `tentacle_device_accounts` (stockage de
//!   l'hôte) : il ne porte NI jeton NI code PIN en clair. Le jeton de chaque
//!   compte va au COFFRE de la plateforme (`account_token_vault_key`).
//! - Un compte est désigné par son serveur ET son identifiant Jellyfin : le
//!   même appareil peut retenir des comptes de plusieurs Jellyfin.
//!
//! « CONNECTÉ SUR CET APPAREIL » — ce que le mot veut dire (F-20) :
//! - En DIRECT, l'appareil retient PLUSIEURS comptes Jellyfin ; chacun est connecté tant que son
//!   jeton est au coffre (`signed_in`). C'est la SESSION qui le pose à chaque ouverture
//!   (`for_session::session_opened`), jamais un écran. « Déconnexion » : le jeton meurt chez
//!   Jellyfin et quitte le coffre, la tuile reste — GRISÉE, « Se reconnecter » —, et ne s'ouvre
//!   plus sans mot de passe ni Quick Connect. « Changer de profil » ne déconnecte personne. Plus
//!   AUCUN compte connecté : la page de connexion du serveur (`DirectLaunch::SignIn`,
//!   `reconnect_candidate`), jamais « Qui regarde ? ».
//! - Avec un SERVEUR Tentacle, l'appareil n'a qu'UN compte connecté (celui qui s'y est connecté) ;
//!   les profils de « Qui regarde ? » sont des séances que le serveur ouvre au nom de ce compte,
//!   jamais des comptes de l'appareil : aucun n'y est « déconnecté ». « Déconnexion » — depuis le
//!   compte ou depuis une séance de profil (D-27) — déconnecte ce compte : la page de connexion.
//! - Dans les deux modes, la déconnexion ne touche RIEN de la Famille : elle vit chez le serveur,
//!   ou chez Jellyfin dans le compte de son propriétaire (`family::direct`).
//!
//! ⚠️ Ces noms traversent le stockage : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::rules::{PinAttemptState, fold_user_id};

/// La clé de stockage du document.
pub const DEVICE_ACCOUNTS_KEY: &str = "tentacle_device_accounts";
/// La version du document.
pub const DEVICE_ACCOUNTS_VERSION: u32 = 1;

/// Un compte mémorisé, désigné par son serveur et son identifiant Jellyfin.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountRef {
    pub server_id: String,
    pub user_id: String,
}

impl AccountRef {
    /// La clé d'un compte sur l'appareil : identifiants pliés (Jellyfin mêle
    /// tirets et casse), `serveur:compte`.
    pub fn key(&self) -> String {
        account_key(&self.server_id, &self.user_id)
    }
}

pub fn account_key(server_id: &str, user_id: &str) -> String {
    format!("{}:{}", fold_user_id(server_id), fold_user_id(user_id))
}

/// Le nom sous lequel le jeton d'un compte se range au coffre de la plateforme.
pub fn account_token_vault_key(account: &AccountRef) -> String {
    format!("tentacle_account_token:{}", account.key())
}

/// Le code PIN LOCAL d'un compte : il verrouille CET APPAREIL, pas le compte —
/// Jellyfin n'en sait rien, un autre appareil non plus. Jamais gardé en clair :
/// `verifier` est une empreinte salée (le format de celles du serveur).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LocalPin {
    pub verifier: String,
    /// Les essais ratés, sur cet appareil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub attempts: Option<PinAttemptState>,
}

/// Un compte Jellyfin mémorisé sur cet appareil.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceAccount {
    /// L'`Id` de `/System/Info/Public` du Jellyfin de ce compte.
    pub server_id: String,
    pub server_url: String,
    pub user_id: String,
    pub name: String,
    /// L'avatar Jellyfin (`PrimaryImageTag`) ; rien sans photo.
    #[serde(default)]
    pub image_tag: Option<String>,
    /// Ce que Jellyfin a dit à la dernière connexion (`Policy.IsAdministrator`) :
    /// seul un administrateur gère des invités en mode direct, par SON jeton.
    #[serde(default)]
    pub is_administrator: bool,
    #[ts(type = "number")]
    pub added_at: i64,
    #[ts(type = "number")]
    pub last_used_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pin: Option<LocalPin>,
    /// Quand l'état du code PIN (posé, changé ou retiré) a été décidé — ici ou
    /// sur un autre appareil (`pin_sync`) : le plus récent l'emporte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub pin_set_at: Option<i64>,
    /// Faux : déconnecté de cet appareil — le compte reste listé, mais son
    /// jeton n'est plus au coffre ; l'ouvrir redemande de se connecter.
    #[serde(default = "yes")]
    pub signed_in: bool,
}

fn yes() -> bool {
    true
}

/// Un Jellyfin que cet appareil connaît : ce qu'il a dit de lui, et les
/// adresses par lesquelles on l'a joint (la plus récemment employée d'abord).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct KnownServer {
    pub server_id: String,
    /// `ServerName` et `Version` de `/System/Info/Public`, quand ils sont connus.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    pub urls: Vec<String>,
    pub last_used_at: i64,
}

impl DeviceAccount {
    pub fn reference(&self) -> AccountRef {
        AccountRef {
            server_id: self.server_id.clone(),
            user_id: self.user_id.clone(),
        }
    }

    pub fn key(&self) -> String {
        account_key(&self.server_id, &self.user_id)
    }
}

/// Le compte que CET appareil ne propose plus de choisir (« Ne plus proposer
/// à l'ouverture ») : la règle des TV et du bureau, reprise telle quelle.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountStay {
    pub account: AccountRef,
    /// S'il avait un code quand on l'a retenu : posé ou retiré depuis, le choix est oublié.
    pub has_pin: bool,
}

/// Le document des comptes de l'appareil.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceAccounts {
    pub v: u32,
    /// Dans l'ordre d'arrivée sur l'appareil.
    pub accounts: Vec<DeviceAccount>,
    /// Les Jellyfin connus de l'appareil (même sans compte encore connecté).
    #[serde(default)]
    pub servers: Vec<KnownServer>,
    /// Le compte ouvert ; rien : « Qui regarde ? », ou la connexion.
    #[serde(default)]
    pub active: Option<AccountRef>,
    #[serde(default)]
    pub stay: Option<AccountStay>,
}

impl Default for DeviceAccounts {
    fn default() -> Self {
        Self {
            v: DEVICE_ACCOUNTS_VERSION,
            accounts: Vec::new(),
            servers: Vec::new(),
            active: None,
            stay: None,
        }
    }
}

impl DeviceAccounts {
    pub fn find(&self, account: &AccountRef) -> Option<&DeviceAccount> {
        let key = account.key();
        self.accounts.iter().find(|candidate| candidate.key() == key)
    }

    pub(crate) fn find_mut(&mut self, account: &AccountRef) -> Option<&mut DeviceAccount> {
        let key = account.key();
        self.accounts.iter_mut().find(|candidate| candidate.key() == key)
    }

    pub fn active_account(&self) -> Option<&DeviceAccount> {
        self.active.as_ref().and_then(|account| self.find(account))
    }
}

/// Lit le document gardé par l'hôte. Absent, illisible, d'une autre version :
/// aucun compte (jamais une erreur). Une entrée abîmée est sautée, les autres
/// gardées ; un doublon ne compte qu'une fois ; `active` et `stay` qui ne
/// désignent plus un compte du document sont oubliés.
pub fn read_device_accounts(raw: Option<&str>) -> DeviceAccounts {
    let Some(document) = raw.and_then(|text| serde_json::from_str::<Value>(text).ok()) else {
        return DeviceAccounts::default();
    };
    if document.get("v").and_then(Value::as_u64) != Some(u64::from(DEVICE_ACCOUNTS_VERSION)) {
        return DeviceAccounts::default();
    }
    let mut accounts: Vec<DeviceAccount> = Vec::new();
    for entry in document.get("accounts").and_then(Value::as_array).into_iter().flatten() {
        let Ok(account) = serde_json::from_value::<DeviceAccount>(entry.clone()) else {
            continue;
        };
        let usable = !account.server_id.is_empty() && !account.user_id.is_empty() && !account.server_url.is_empty();
        if usable && !accounts.iter().any(|known| known.key() == account.key()) {
            accounts.push(account);
        }
    }
    let servers = document.get("servers").and_then(Value::as_array).into_iter().flatten();
    let servers: Vec<KnownServer> = servers
        .filter_map(|entry| serde_json::from_value(entry.clone()).ok())
        .collect();
    let mut read = DeviceAccounts {
        accounts,
        servers: servers
            .into_iter()
            .filter(|server| !server.server_id.is_empty() && !server.urls.is_empty())
            .collect(),
        ..DeviceAccounts::default()
    };
    let known = |account: &AccountRef| read.find(account).is_some();
    let active: Option<AccountRef> = document
        .get("active")
        .and_then(|value| serde_json::from_value(value.clone()).ok());
    let stay: Option<AccountStay> = document
        .get("stay")
        .and_then(|value| serde_json::from_value(value.clone()).ok());
    // Un compte déconnecté de l'appareil n'est jamais la session en cours.
    let active = active.filter(|account| read.find(account).is_some_and(|known| known.signed_in));
    let stay = stay.filter(|stay| known(&stay.account));
    read.active = active;
    read.stay = stay;
    read
}

/// Le texte à garder sous `DEVICE_ACCOUNTS_KEY`.
pub fn write_device_accounts(accounts: &DeviceAccounts) -> String {
    serde_json::to_string(accounts).unwrap_or_else(|_| format!("{{\"v\":{DEVICE_ACCOUNTS_VERSION},\"accounts\":[]}}"))
}

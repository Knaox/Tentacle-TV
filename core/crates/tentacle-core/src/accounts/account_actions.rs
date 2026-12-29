//! COMPTE ET SÉCURITÉ — les gestes du compte que l'écran des réglages offre
//! (`ChangePasswordSection`, `useProfileActions` du web) : changer le mot de passe
//! (avec un serveur : `POST /api/auth/change-password` ; sans : Jellyfin,
//! `POST /Users/{id}/Password`) et supprimer son compte (`DELETE /api/auth/account`,
//! jamais un administrateur). Un refus est un code d'une liste fermée.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::iso_date::js_date_parse;
use crate::host::HttpMethod;
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::session::{SessionMode, TentacleError};

/// Le plus court mot de passe que le serveur accepte (`routes/authAccount.ts`) : dit avant l'envoi, jamais après.
pub const PASSWORD_MIN: u32 = 6;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccountActionIntent {
    /// Ce qu'un mot de passe doit être, pour le dire pendant qu'on l'écrit.
    PasswordRule,
    ChangePassword {
        current: String,
        next: String,
    },
    DeleteAccount,
    /// Mes appareils jumelés (`GET /api/pair/my-devices`) : `[{ id, name, lastSeen }]`.
    PairedDevices,
    /// Révoquer un de mes appareils ; déjà révoqué ailleurs (404) : c'est fait aussi.
    RevokeDevice {
        id: String,
    },
    /// Remettre à zéro le profil de goût des recommandations (`POST /api/reco/profile/reset`).
    ResetTasteProfile,
    /// Les comptes liés (`GET /api/external/accounts`) : TMDB, et la file de synchronisation des notes.
    LinkedAccounts,
    /// Lier (`POST`) ou délier (`DELETE`) la session invitée TMDB ; rend l'état relu.
    LinkTmdb {
        link: bool,
    },
    /// Rejouer les synchronisations en échec (`POST /api/external/resync`) ; rend l'état relu.
    ResyncRatings,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum AccountActionAnswer {
    PasswordRule {
        min_length: u32,
    },
    ChangePassword,
    DeleteAccount,
    PairedDevices {
        devices: Vec<PairedDevice>,
    },
    RevokeDevice,
    ResetTasteProfile,
    LinkedAccounts {
        accounts: LinkedAccounts,
    },
    /// L'état relu après le geste.
    LinkTmdb {
        accounts: LinkedAccounts,
    },
    ResyncRatings {
        accounts: LinkedAccounts,
    },
}

/// Les comptes liés (`ExternalAccountsStatus`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinkedAccounts {
    /// TMDB : la clé est posée sur le serveur, et ce compte y a sa session invitée.
    pub tmdb_configured: bool,
    pub tmdb_linked: bool,
    /// La file de synchronisation des notes.
    pub synced: f64,
    pub pending: f64,
    pub failed: f64,
}

/// Lit la réponse du serveur ; un champ absent vaut faux, ou zéro.
pub fn linked_accounts_of(value: &Value) -> LinkedAccounts {
    let flag = |pointer: &str| value.pointer(pointer).and_then(Value::as_bool).unwrap_or(false);
    let count = |pointer: &str| value.pointer(pointer).and_then(Value::as_f64).unwrap_or(0.0);
    LinkedAccounts {
        tmdb_configured: flag("/tmdb/configured"),
        tmdb_linked: flag("/tmdb/linked"),
        synced: count("/sync/synced"),
        pending: count("/sync/pending"),
        failed: count("/sync/failed"),
    }
}

async fn linked_accounts(context: &CoreContext) -> Result<LinkedAccounts, Refusal> {
    Ok(linked_accounts_of(
        &context.tentacle()?.get::<Value>("/api/external/accounts").await?,
    ))
}

/// Un de mes appareils jumelés ; `last_seen_ms` : sa dernière activité (ms), si lisible.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub last_seen_ms: Option<i64>,
}

/// La liste du serveur, lue (pur) : une ligne sans identifiant est ignorée.
pub fn paired_devices_of(list: &Value) -> Vec<PairedDevice> {
    let text = |device: &Value, key: &str| device.get(key).and_then(Value::as_str).map(str::to_owned);
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|device| {
            Some(PairedDevice {
                id: text(device, "id").filter(|id| !id.is_empty())?,
                name: text(device, "name").unwrap_or_default(),
                last_seen_ms: text(device, "lastSeen").as_deref().and_then(js_date_parse),
            })
        })
        .collect()
}

/// Le mot de passe actuel n'est pas le bon.
pub const REFUSAL_PASSWORD_WRONG: &str = "accounts_password_wrong";
/// Le nouveau mot de passe est vide.
pub const REFUSAL_PASSWORD_EMPTY: &str = "accounts_password_empty";
/// Un administrateur ne supprime pas son compte d'ici.
pub const REFUSAL_DELETE_ADMIN: &str = "accounts_delete_admin";

async fn change_password(context: &CoreContext, current: &str, next: &str) -> Result<(), Refusal> {
    if next.is_empty() {
        return Err(Refusal(REFUSAL_PASSWORD_EMPTY));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if session.mode == SessionMode::Direct {
        let client = context.jellyfin().map_err(|error| Refusal(error.code()))?;
        let path = format!("/Users/{}/Password", session.user.id);
        let request = JellyfinRequest::post(path).json(&json!({ "CurrentPw": current, "NewPw": next }));
        return match client.execute(request).await {
            Ok(()) => Ok(()),
            Err(JellyfinError::Forbidden | JellyfinError::Unauthorized) => Err(Refusal(REFUSAL_PASSWORD_WRONG)),
            Err(error) => Err(Refusal(error.code())),
        };
    }
    let server = context.tentacle()?;
    let body = json!({ "currentPassword": current, "newPassword": next });
    let request = server
        .request(HttpMethod::Post, "/api/auth/change-password", &[])
        .json(&body);
    match server.send(request, "/api/auth/change-password").await {
        Ok(_) => Ok(()),
        Err(TentacleError::Status(400) | TentacleError::Forbidden) => Err(Refusal(REFUSAL_PASSWORD_WRONG)),
        Err(error) => Err(error.into()),
    }
}

async fn delete_account(context: &CoreContext) -> Result<(), Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if session.user.is_admin {
        return Err(Refusal(REFUSAL_DELETE_ADMIN));
    }
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Delete, "/api/auth/account", &[]);
    match server.send(request, "/api/auth/account").await {
        Ok(_) => Ok(()),
        Err(TentacleError::Forbidden) => Err(Refusal(REFUSAL_DELETE_ADMIN)),
        Err(error) => Err(error.into()),
    }
}

/// Un identifiant dans un chemin : seuls lettres, chiffres, `-` et `_` passent tels quels.
pub(crate) fn urlencoding_path(id: &str) -> String {
    id.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c.to_string(),
            other => format!("%{:02X}", other as u32 & 0xff),
        })
        .collect()
}

pub async fn handle_account_action(
    context: &CoreContext,
    intent: AccountActionIntent,
) -> Result<AccountActionAnswer, Refusal> {
    Ok(match intent {
        AccountActionIntent::PasswordRule => AccountActionAnswer::PasswordRule {
            min_length: PASSWORD_MIN,
        },
        AccountActionIntent::ChangePassword { current, next } => {
            change_password(context, &current, &next).await?;
            AccountActionAnswer::ChangePassword
        }
        AccountActionIntent::DeleteAccount => {
            delete_account(context).await?;
            AccountActionAnswer::DeleteAccount
        }
        AccountActionIntent::PairedDevices => AccountActionAnswer::PairedDevices {
            devices: paired_devices_of(&context.tentacle()?.get::<Value>("/api/pair/my-devices").await?),
        },
        AccountActionIntent::RevokeDevice { id } => {
            let path = format!("/api/pair/my-devices/{}", urlencoding_path(&id));
            match context
                .tentacle()?
                .write(HttpMethod::Delete, &path, None::<&Value>)
                .await
            {
                Ok(_) | Err(TentacleError::NotFound) => AccountActionAnswer::RevokeDevice,
                Err(error) => return Err(error.into()),
            }
        }
        AccountActionIntent::LinkedAccounts => AccountActionAnswer::LinkedAccounts {
            accounts: linked_accounts(context).await?,
        },
        AccountActionIntent::LinkTmdb { link } => {
            let server = context.tentacle()?;
            let path = "/api/external/tmdb/guest-session";
            if link {
                let _: Value = server.post(path, &json!({})).await?;
            } else {
                server.write(HttpMethod::Delete, path, None::<&Value>).await?;
            }
            AccountActionAnswer::LinkTmdb {
                accounts: linked_accounts(context).await?,
            }
        }
        AccountActionIntent::ResyncRatings => {
            let _: Value = context.tentacle()?.post("/api/external/resync", &json!({})).await?;
            AccountActionAnswer::ResyncRatings {
                accounts: linked_accounts(context).await?,
            }
        }
        AccountActionIntent::ResetTasteProfile => {
            let _: Value = context.tentacle()?.post("/api/reco/profile/reset", &json!({})).await?;
            AccountActionAnswer::ResetTasteProfile
        }
    })
}

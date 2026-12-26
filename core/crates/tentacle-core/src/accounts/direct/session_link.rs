//! Le lien entre les comptes mémorisés et la SESSION du cœur : ce que le
//! coffre garde d'un compte, et comment un compte devient (ou cesse d'être) la
//! session en cours.
//!
//! ⚠️ À CONVENIR AVEC LE SOCLE : la session est son domaine. Faute d'une
//! fonction « adopter une session » chez lui, ce module écrit lui-même les
//! trois clés d'une session directe (`tentacle_token`, `tentacle_user`,
//! `tentacle_direct_session`) puis l'installe (`session::install`) — les
//! formats sont les siens (`DirectRecord`). Dès qu'il l'offre, tout passe par lui.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::{AccountRef, DeviceAccount, account_token_vault_key};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HostError;
use crate::jellyfin::{JellyfinAccess, JellyfinClient, JellyfinIdentity, JellyfinRequest, JellyfinRoute};
use crate::session::{DirectRecord, Session, SessionMode, SessionUser};

const KEY_TOKEN: &str = "tentacle_token";
const KEY_USER: &str = "tentacle_user";
const KEY_DIRECT: &str = "tentacle_direct_session";
/// Jellyfin n'est pas attendu plus de 3 s pour apprendre qu'un jeton s'en va.
const FAREWELL_TIMEOUT_MS: u64 = 3_000;

/// Le mode direct seul mémorise des comptes : avec un serveur, c'est lui qui tient les profils.
pub const REFUSAL_DIRECT_ONLY: &str = "accounts_direct_only";

/// Ce que le COFFRE garde d'un compte mémorisé : de quoi rouvrir sa session
/// sans redemander son mot de passe. Jamais dans le stockage de l'app.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSecret {
    /// Le jeton de l'UTILISATEUR chez Jellyfin.
    pub token: String,
    /// Le compte tel que Jellyfin l'a rendu (ce que porte `tentacle_user`).
    pub user: Value,
    /// L'identité d'appareil sous laquelle ce jeton a été émis (une par compte).
    pub device_id: String,
    pub server_id: Option<String>,
}

fn host(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// La session directe en cours : son compte, et son secret.
pub fn current_direct(context: &CoreContext) -> Result<(Session, AccountSecret), Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let secret = direct_secret(&session)?;
    Ok(((*session).clone(), secret))
}

/// Le secret d'une session directe (celle qui s'ouvre, ou celle en cours) : de quoi la rouvrir.
pub fn direct_secret(session: &Session) -> Result<AccountSecret, Refusal> {
    if session.mode != SessionMode::Direct {
        return Err(Refusal(REFUSAL_DIRECT_ONLY));
    }
    let token = session.jellyfin.token.clone().ok_or(Refusal("no_session"))?;
    Ok(AccountSecret {
        token,
        user: session.user.raw.clone(),
        device_id: session.jellyfin.identity.device_id.clone(),
        server_id: session.server_id.clone(),
    })
}

pub async fn keep_secret(context: &CoreContext, account: &AccountRef, secret: &AccountSecret) -> Result<(), Refusal> {
    context
        .services
        .vault
        .set_json(&account_token_vault_key(account), secret)
        .await
        .map_err(host)
}

pub async fn read_secret(context: &CoreContext, account: &AccountRef) -> Result<Option<AccountSecret>, Refusal> {
    context
        .services
        .vault
        .get_json(&account_token_vault_key(account))
        .await
        .map_err(host)
}

pub(super) async fn access_of(
    context: &CoreContext,
    account: &DeviceAccount,
    secret: &AccountSecret,
) -> Result<JellyfinAccess, Refusal> {
    let device = context.services.device().await.map_err(host)?;
    Ok(JellyfinAccess {
        base_url: account.server_url.clone(),
        route: JellyfinRoute::Direct,
        identity: JellyfinIdentity::new(&device, secret.device_id.clone()),
        token: Some(secret.token.clone()),
        with_credentials: false,
    })
}

/// Ce compte devient la session en cours : rangée sous les clés de la session
/// directe, puis installée (les clients l'apprennent par `session/changed`).
pub async fn adopt(context: &CoreContext, account: &DeviceAccount, secret: AccountSecret) -> Result<(), Refusal> {
    let access = access_of(context, account, &secret).await?;
    let user = SessionUser::from_json(secret.user).ok_or(Refusal("accounts_secret_unreadable"))?;
    let record = DirectRecord {
        base_url: access.base_url.clone(),
        server_id: secret.server_id.clone(),
        device_id: secret.device_id,
        token_mark: Some(crate::session::token_mark(&secret.token)),
    };
    let store = &context.services.store;
    store.set(KEY_TOKEN, &secret.token).await.map_err(host)?;
    store.set_json(KEY_USER, &user.raw).await.map_err(host)?;
    store.set_json(KEY_DIRECT, &record).await.map_err(host)?;
    let session = Session {
        mode: SessionMode::Direct,
        user,
        jellyfin: access,
        server: None,
        server_id: secret.server_id,
    };
    crate::session::install(context, Some(session));
    Ok(())
}

/// Plus de session en cours (« Changer de profil », compte oublié) : effacée
/// ICI seulement — le jeton du compte reste au coffre, Jellyfin n'en sait rien.
pub async fn release(context: &CoreContext) -> Result<(), Refusal> {
    let store = &context.services.store;
    for key in [KEY_TOKEN, KEY_USER, KEY_DIRECT] {
        store.remove(key).await.map_err(host)?;
    }
    context.session.set_keep_alive(None);
    crate::session::install(context, None);
    Ok(())
}

/// Retire du coffre le secret d'un compte, sans rien dire à Jellyfin.
pub async fn drop_secret(context: &CoreContext, account: &AccountRef) -> Result<(), Refusal> {
    context
        .services
        .vault
        .remove(&account_token_vault_key(account))
        .await
        .map_err(host)
}

/// Oublie le secret d'un compte : Jellyfin est prévenu (le jeton meurt chez
/// lui) sans qu'on l'attende, puis le coffre est vidé quoi qu'il ait répondu.
pub async fn forget_secret(context: &CoreContext, account: &DeviceAccount) -> Result<(), Refusal> {
    let reference = account.reference();
    if let Some(secret) = read_secret(context, &reference).await? {
        farewell(context, account, &secret).await;
    }
    drop_secret(context, &reference).await
}

/// L'adieu à Jellyfin : le jeton meurt chez lui, attendu un délai court au
/// plus. N'écrit rien sur l'appareil.
pub(super) async fn farewell(context: &CoreContext, account: &DeviceAccount, secret: &AccountSecret) {
    if let Ok(access) = access_of(context, account, secret).await {
        let client = JellyfinClient::new(context, access, context.session.watch().clone());
        let logout = client.execute(JellyfinRequest::post("/Sessions/Logout").telemetry());
        let _ = context.timers.timeout(FAREWELL_TIMEOUT_MS, logout).await;
    }
}

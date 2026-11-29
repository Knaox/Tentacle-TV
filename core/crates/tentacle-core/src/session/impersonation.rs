//! « VOIR EN TANT QUE » — un administrateur parcourt l'app avec le jeton court
//! d'un compte (8 h, jamais administrateur), signé par le serveur
//! (`POST /api/admin/impersonate`). Pendant de `apps/web/src/lib/impersonation.ts`
//! (gelé), MÊMES clés de stockage :
//!
//! | Clé | Valeur |
//! |---|---|
//! | `tentacle_impersonation` | `{"adminName","targetUserId","targetName"}` : le bandeau « Quitter le mode » |
//! | `tentacle_admin_user` | le compte de l'administrateur, mis de côté |
//! | `tentacle_admin_token` | son jeton, mis de côté (le web garde le sien en cookie : absent) |
//!
//! Chaque bascule passe par `install` : la session change d'un bloc, les
//! écrans repartent de zéro (`session/changed`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::install;
use super::state::{Session, SessionMode, SessionUser, SessionView};
use super::store;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HostError, HttpMethod};

pub const KEY_IMPERSONATION: &str = "tentacle_impersonation";
pub const KEY_ADMIN_USER: &str = "tentacle_admin_user";
pub const KEY_ADMIN_TOKEN: &str = "tentacle_admin_token";

/// Ce que dit le bandeau.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImpersonationState {
    pub admin_name: String,
    pub target_user_id: String,
    pub target_name: String,
}

fn host_refusal(_: HostError) -> Refusal {
    Refusal("storage_unavailable")
}

async fn clear_keys(context: &CoreContext) -> Result<(), Refusal> {
    let store = &context.services.store;
    for key in [KEY_IMPERSONATION, KEY_ADMIN_USER, KEY_ADMIN_TOKEN] {
        store.remove(key).await.map_err(host_refusal)?;
    }
    Ok(())
}

/// Ouvre une session serveur pour ce compte et ce jeton, sur le même serveur.
async fn adopt(
    context: &CoreContext,
    server_url: &str,
    user: SessionUser,
    token: Option<String>,
) -> Result<SessionView, Refusal> {
    let (jellyfin, server) = store::server_access(context, server_url, token)
        .await
        .map_err(host_refusal)?;
    let server_id = user.raw.get("ServerId").and_then(Value::as_str).map(str::to_owned);
    let session = Session {
        mode: SessionMode::Server,
        user,
        jellyfin,
        server: Some(server),
        server_id,
    };
    store::save(context, &session).await.map_err(host_refusal)?;
    install(context, Some(session)).ok_or(Refusal("internal"))
}

/// Le mode en cours, ou `None` — un état qui ne correspond plus à la session
/// (jeton expiré, reconnexion de l'administrateur) est effacé.
pub async fn state(context: &CoreContext) -> Result<Option<ImpersonationState>, Refusal> {
    let store = &context.services.store;
    let Some(state) = store
        .get_json::<ImpersonationState>(KEY_IMPERSONATION)
        .await
        .map_err(host_refusal)?
    else {
        return Ok(None);
    };
    if context.session.user_id().as_deref() != Some(state.target_user_id.as_str()) {
        clear_keys(context).await?;
        return Ok(None);
    }
    Ok(Some(state))
}

/// Entre dans le mode : le serveur signe le jeton, l'administrateur est mis de côté.
pub async fn start(context: &CoreContext, user_id: &str) -> Result<SessionView, Refusal> {
    let current = context.session.current().ok_or(Refusal("no_session"))?;
    let server = context.tentacle()?;
    let server_url = server.access().server_url.clone();
    let request = server
        .request(HttpMethod::Post, "/api/admin/impersonate", &[])
        .json(&json!({ "userId": user_id }));
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|_| Refusal("network_error"))?;
    if !response.is_success() {
        return Err(Refusal(match response.status {
            400 => "impersonate_refused",
            401 | 403 => "server_forbidden",
            404 => "unknown_user",
            _ => "server_error",
        }));
    }
    let body = response.json::<Value>().ok_or(Refusal("server_unreadable"))?;
    let token = body.get("token").and_then(Value::as_str).map(str::to_owned);
    let user = body
        .get("user")
        .cloned()
        .and_then(SessionUser::from_json)
        .ok_or(Refusal("server_unreadable"))?;
    let store = &context.services.store;
    store
        .set_json(KEY_ADMIN_USER, &current.user.raw)
        .await
        .map_err(host_refusal)?;
    match &current.jellyfin.token {
        Some(token) => store.set(KEY_ADMIN_TOKEN, token).await.map_err(host_refusal)?,
        None => store.remove(KEY_ADMIN_TOKEN).await.map_err(host_refusal)?,
    }
    let state = ImpersonationState {
        admin_name: current.user.name.clone(),
        target_user_id: user.id.clone(),
        target_name: user.name.clone(),
    };
    store.set_json(KEY_IMPERSONATION, &state).await.map_err(host_refusal)?;
    adopt(context, &server_url, user, token).await
}

/// Quitte le mode : le serveur le constate (sur le web il rend le cookie de
/// l'administrateur), puis la session de l'administrateur revient — même si
/// le serveur ne répond pas.
pub async fn stop(context: &CoreContext) -> Result<SessionView, Refusal> {
    let store = &context.services.store;
    let admin = store
        .get_json::<Value>(KEY_ADMIN_USER)
        .await
        .map_err(host_refusal)?
        .and_then(SessionUser::from_json)
        .ok_or(Refusal("no_impersonation"))?;
    let token = store.get(KEY_ADMIN_TOKEN).await.map_err(host_refusal)?;
    let server = context.tentacle()?;
    let server_url = server.access().server_url.clone();
    let _ = server
        .write(HttpMethod::Post, "/api/auth/impersonate/stop", None::<&Value>)
        .await;
    clear_keys(context).await?;
    // `save` réécrit `tentacle_token` et `tentacle_user` : la session d'avant, telle quelle.
    adopt(context, &server_url, admin, token.filter(|t| !t.is_empty())).await
}

//! La session EN DIRECT : l'app se connecte à Jellyfin sans serveur
//! Tentacle, par le nom et le mot de passe du compte
//! (`POST /Users/AuthenticateByName`), et garde le jeton de l'UTILISATEUR.
//!
//! Le mot de passe ne fait que passer : il n'est ni gardé ni journalisé.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::state::{Session, SessionMode, SessionUser, SessionView};
use super::{install, store};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HostError;
use crate::jellyfin::{
    JellyfinAccess, JellyfinClient, JellyfinError, JellyfinIdentity, JellyfinRequest, JellyfinRoute, direct_device_id,
};
use crate::net::normalize_base_url;

/// Le temps laissé aux requêtes qui suivent une connexion avant que leurs
/// 401 ne comptent de nouveau (le `setTimeout(…, 2000)` de `useAuth`).
const LOGIN_SETTLE_MS: u64 = 2_000;
/// Une déconnexion n'attend pas un serveur muet (3 s, comme aujourd'hui).
const LOGOUT_TIMEOUT_MS: u64 = 3_000;

/// Ce que Jellyfin rend à une authentification réussie.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct AuthResult {
    pub user: Value,
    pub access_token: String,
    pub server_id: Option<String>,
}

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// Une adresse de Jellyfin utilisable : `http(s)://…`, sans barre finale.
pub(super) fn jellyfin_base_url(raw: &str) -> Result<String, Refusal> {
    let url = normalize_base_url(raw);
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        Ok(url.to_owned())
    } else {
        Err(Refusal("invalid_url"))
    }
}

/// L'accès à un Jellyfin en direct, sous l'identité `device_id`, sans jeton.
pub(super) async fn direct_access(
    context: &CoreContext,
    base_url: String,
    device_id: String,
) -> Result<JellyfinAccess, Refusal> {
    let device = context.services.device().await.map_err(host_refusal)?;
    Ok(JellyfinAccess {
        base_url,
        route: JellyfinRoute::Direct,
        identity: JellyfinIdentity::new(&device, device_id),
        token: None,
        with_credentials: false,
    })
}

/// Ouvre la session d'après la réponse de Jellyfin : la garde, la range, la dit.
pub(super) async fn open(
    context: &CoreContext,
    mut access: JellyfinAccess,
    result: AuthResult,
) -> Result<SessionView, Refusal> {
    let user = SessionUser::from_json(result.user).ok_or(Refusal("jellyfin_unreadable"))?;
    access.token = Some(result.access_token);
    let session = Session {
        mode: SessionMode::Direct,
        user,
        jellyfin: access,
        server: None,
        server_id: result.server_id,
    };
    store::save(context, &session).await.map_err(host_refusal)?;
    // L'appareil retient le compte AVANT que les clients apprennent la session (F-24). Au mieux :
    // une plateforme sans coffre ne retient aucun compte, mais se connecte quand même.
    let _ = crate::accounts::direct::session_opened(context, &session).await;
    install(context, Some(session)).ok_or(Refusal("internal"))
}

/// `session/loginDirect` — le nom et le mot de passe du compte, chez Jellyfin.
pub async fn login(
    context: &CoreContext,
    base_url: &str,
    username: &str,
    password: &str,
) -> Result<SessionView, Refusal> {
    let base_url = jellyfin_base_url(base_url)?;
    let seed = store::device_seed(context).await.map_err(host_refusal)?;
    let access = direct_access(context, base_url, direct_device_id(&seed, username)).await?;

    let watch = context.session.watch().clone();
    watch.set_logging_in(true);
    let client = JellyfinClient::new(context, access.clone(), watch.clone());
    let request =
        JellyfinRequest::post("/Users/AuthenticateByName").json(&json!({ "Username": username, "Pw": password }));
    let result = client.fetch::<AuthResult>(request).await;
    context
        .timers
        .after(LOGIN_SETTLE_MS, move || watch.set_logging_in(false));

    match result {
        Ok(result) => open(context, access, result).await,
        // Jellyfin dit 401 pour un nom ou un mot de passe faux — et 400 pour
        // un nom qu'il ne sait pas lire.
        Err(JellyfinError::Unauthorized | JellyfinError::Status(400)) => Err(Refusal("invalid_credentials")),
        Err(error) => Err(error.into()),
    }
}

/// La déconnexion d'une session en direct : Jellyfin est prévenu (le jeton
/// meurt chez lui) sans qu'on l'attende plus de 3 s, puis tout est effacé ICI
/// quoi qu'il ait répondu.
pub async fn logout(context: &CoreContext) -> Result<(), Refusal> {
    if let Ok(client) = context.jellyfin() {
        let farewell = client.execute(JellyfinRequest::post("/Sessions/Logout").telemetry());
        let _ = context.timers.timeout(LOGOUT_TIMEOUT_MS, farewell).await;
    }
    close(context).await
}

/// Ferme la session locale : stockage effacé, domaines prévenus.
pub(super) async fn close(context: &CoreContext) -> Result<(), Refusal> {
    context.session.set_pending(None);
    store::clear(context).await.map_err(host_refusal)?;
    install(context, None);
    Ok(())
}

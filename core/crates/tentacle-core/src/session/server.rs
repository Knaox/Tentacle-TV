//! La session PAR LE SERVEUR TENTACLE — exactement comme les clients
//! d'aujourd'hui (contrat réseau gelé) :
//!
//! | Plateforme | Connexion | Déconnexion |
//! |---|---|---|
//! | web | `POST /api/auth/login`, cookie posé par le serveur | `POST /api/auth/logout`, cookie joint |
//! | mobile | `POST /api/auth/login`, identifiants gardés pour la ré-authentification | effacement local |
//! | bureau | `POST /api/jellyfin/Users/AuthenticateByName` par le proxy | `POST /api/auth/logout` en `Bearer` |
//!
//! La TV ne se connecte pas par mot de passe : elle se jumelle (pas encore
//! porté). Le mot de passe ne fait que passer, sauf sur le mobile, qui le
//! garde au coffre comme aujourd'hui (`tentacle_credentials`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::direct::AuthResult;
use super::state::{Session, SessionMode, SessionUser, SessionView};
use super::store::{self, KEY_CREDENTIALS, KEY_DEVICE_ID_JF, KEY_SERVER_URL};
use super::tentacle::TentacleAccess;
use super::{SessionEvent, install};
use crate::accounts::access::account_connect_refusal_of;
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{HostError, HttpMethod, HttpRequest, Platform};
use crate::jellyfin::{JellyfinClient, JellyfinError, JellyfinRequest};
use crate::net::{RefusedResponse, Upstream, build_url, normalize_base_url};

/// Une déconnexion n'attend pas un serveur muet (`LOGOUT_BUDGET_MS`).
const LOGOUT_BUDGET_MS: u64 = 3_000;
/// Le temps laissé aux requêtes qui suivent une connexion (`useAuth`).
const LOGIN_SETTLE_MS: u64 = 2_000;

/// Ce que `POST /api/auth/login` rend.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct ServerLogin {
    #[serde(flatten)]
    pub auth: AuthResult,
    /// L'identité d'appareil que le serveur a présentée à Jellyfin : le
    /// client l'ADOPTE. Absente d'un serveur d'avant.
    pub device_id: Option<String>,
}

/// Les identifiants que le mobile garde pour se ré-authentifier — le JSON de
/// `storeCredentials`, dans cet ordre.
#[derive(Serialize, Deserialize)]
pub(super) struct Credentials {
    pub username: String,
    pub password: String,
}

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// L'adresse du serveur : celle qu'on donne, sinon celle de l'app.
async fn server_url_of(context: &CoreContext, given: Option<&str>) -> Result<String, Refusal> {
    if let Some(url) = given.map(normalize_base_url).filter(|url| !url.is_empty()) {
        return Ok(url.to_owned());
    }
    let stored = context
        .services
        .store
        .get(KEY_SERVER_URL)
        .await
        .map_err(host_refusal)?
        .filter(|url| !url.is_empty());
    stored
        .or_else(|| context.session.settings().web_server_url)
        .ok_or(Refusal("no_server_url"))
}

/// `POST /api/auth/login` — rend la réponse, ou le refus en liste fermée.
/// Un refus du serveur (403 : compte désactivé, bloqué, hors plage, trop de
/// sessions) est montré aux guets, qui en lisent la raison.
pub(super) async fn post_login(
    context: &CoreContext,
    server_url: &str,
    username: &str,
    password: &str,
) -> Result<ServerLogin, Refusal> {
    let device = context.services.device().await.map_err(host_refusal)?;
    // La GRAINE, jamais l'identité adoptée : le serveur la re-hacherait.
    let seed = store::device_seed(context).await.map_err(host_refusal)?;
    let none: [(&str, &str); 0] = [];
    let request = HttpRequest::new(HttpMethod::Post, build_url(server_url, "/api/auth/login", &none))
        .json(&json!({
            "username": username, "password": password,
            "deviceId": seed, "client": device.client_name, "device": device.device_name,
        }))
        .credentials(device.platform == Platform::Web)
        .timeout(context.net.request_timeout_ms());
    let response = match context.host.http.send(request).await {
        Ok(response) => response,
        Err(error) => {
            context.net.report_suspect();
            return Err(Refusal(error.code()));
        }
    };
    if response.is_success() {
        return response.json().ok_or(Refusal("server_unreadable"));
    }
    context.events.emit(&Event::Session(SessionEvent::LoginRefused {
        status: response.status,
        refusal: response
            .json::<Value>()
            .and_then(|body| account_connect_refusal_of(&body)),
    }));
    context.net.report_refused(&RefusedResponse {
        upstream: Upstream::Tentacle,
        path: "/api/auth/login",
        response: &response,
    });
    Err(Refusal(match response.status {
        400 | 401 => "invalid_credentials",
        403 => "account_refused",
        502 => "jellyfin_unavailable",
        503 => "server_unavailable",
        _ => "server_error",
    }))
}

/// Ouvre la session serveur d'après une authentification réussie.
pub(super) async fn open(context: &CoreContext, server_url: &str, auth: AuthResult) -> Result<SessionView, Refusal> {
    let user = SessionUser::from_json(auth.user).ok_or(Refusal("server_unreadable"))?;
    let (jellyfin, server) = store::server_access(context, server_url, Some(auth.access_token))
        .await
        .map_err(host_refusal)?;
    let device = context.services.device().await.map_err(host_refusal)?;
    // Le web tient l'adresse de sa page ; les autres la gardent pour la reprise.
    if device.platform != Platform::Web {
        context
            .services
            .store
            .set(KEY_SERVER_URL, &server.server_url)
            .await
            .map_err(host_refusal)?;
    }
    let session = Session {
        mode: SessionMode::Server,
        user,
        jellyfin,
        server: Some(server),
        server_id: auth.server_id,
    };
    store::save(context, &session).await.map_err(host_refusal)?;
    install(context, Some(session)).ok_or(Refusal("internal"))
}

/// `session/loginServer` — le nom et le mot de passe, par le serveur Tentacle.
pub async fn login(
    context: &CoreContext,
    server_url: Option<&str>,
    username: &str,
    password: &str,
) -> Result<SessionView, Refusal> {
    let server_url = server_url_of(context, server_url).await?;
    let platform = context.services.device().await.map_err(host_refusal)?.platform;
    let watch = context.session.watch().clone();
    watch.set_logging_in(true);
    let settle = watch.clone();
    context
        .timers
        .after(LOGIN_SETTLE_MS, move || settle.set_logging_in(false));

    if platform == Platform::Desktop {
        // Le bureau s'authentifie lui-même, à travers le proxy : son en-tête
        // arrive intact chez Jellyfin, rien à adopter.
        let (access, _) = store::server_access(context, &server_url, None)
            .await
            .map_err(host_refusal)?;
        let request =
            JellyfinRequest::post("/Users/AuthenticateByName").json(&json!({ "Username": username, "Pw": password }));
        return match JellyfinClient::new(context, access, watch)
            .fetch::<AuthResult>(request)
            .await
        {
            Ok(auth) => open(context, &server_url, auth).await,
            Err(JellyfinError::Unauthorized | JellyfinError::Status(400)) => Err(Refusal("invalid_credentials")),
            Err(JellyfinError::Forbidden) => Err(Refusal("account_refused")),
            Err(error) => Err(error.into()),
        };
    }

    let login = post_login(context, &server_url, username, password).await?;
    let store = &context.services.store;
    if let Some(device_id) = login.device_id.as_deref().filter(|id| !id.is_empty()) {
        store.set(KEY_DEVICE_ID_JF, device_id).await.map_err(host_refusal)?;
    }
    if platform == Platform::Mobile {
        let credentials = Credentials {
            username: username.to_owned(),
            password: password.to_owned(),
        };
        store
            .set_json(KEY_CREDENTIALS, &credentials)
            .await
            .map_err(host_refusal)?;
    }
    open(context, &server_url, login.auth).await
}

/// Prévient le serveur que le compte s'en va, sans l'attendre plus de 3 s et
/// sans que son silence empêche quoi que ce soit.
async fn farewell(context: &CoreContext, server: &TentacleAccess, platform: Platform) {
    let none: [(&str, &str); 0] = [];
    let request = HttpRequest::new(
        HttpMethod::Post,
        build_url(&server.server_url, "/api/auth/logout", &none),
    );
    let request = match (platform, &server.token) {
        // Le navigateur : son cookie dit qui part.
        (Platform::Web, _) => request.credentials(true),
        // Le bureau : la session PERSONNELLE, en `Bearer`.
        (Platform::Desktop, Some(token)) => request.header("Authorization", format!("Bearer {token}")),
        // Le mobile ne prévient pas le serveur (comme aujourd'hui).
        _ => return,
    };
    let _ = context
        .timers
        .timeout(
            LOGOUT_BUDGET_MS,
            context.host.http.send(request.timeout(LOGOUT_BUDGET_MS as u32)),
        )
        .await;
}

/// La déconnexion d'une session serveur : le serveur est prévenu, puis tout
/// est effacé ICI quoi qu'il ait répondu.
pub async fn logout(context: &CoreContext, session: &Session) -> Result<(), Refusal> {
    let platform = context.services.device().await.map_err(host_refusal)?.platform;
    // La séance d'un PROFIL : elle s'oublie, et le compte de l'appareil part avec elle (D-27).
    let personal = crate::family::picker_door::forget_profile_for_logout(context).await;
    if let Some(server) = &session.server {
        farewell(context, server, platform).await;
        if let Some(token) = personal {
            let account = TentacleAccess {
                token: Some(token),
                ..server.clone()
            };
            // Le mobile aussi : le serveur coupe les profils ouverts sur l'appareil (`accountLogout.ts`).
            let voice = match platform {
                Platform::Mobile => Platform::Desktop,
                other => other,
            };
            farewell(context, &account, voice).await;
        }
    }
    context.session.set_pending(None);
    store::clear(context).await.map_err(host_refusal)?;
    if platform == Platform::Mobile {
        context
            .services
            .store
            .remove(KEY_CREDENTIALS)
            .await
            .map_err(host_refusal)?;
    }
    install(context, None);
    Ok(())
}

/// `session/changeServer` — quitter ce serveur pour un autre : la session est
/// fermée, puis son adresse et l'identité adoptée sont oubliées. La graine de
/// l'appareil reste.
pub async fn change_server(context: &CoreContext) -> Result<(), Refusal> {
    // Les vues d'extension que ce serveur avait servies à ce compte restent chez lui.
    if let Some(owner) = crate::extensions::pages::kept::owner(context) {
        let _ = crate::extensions::pages::kept::forget(&context.storage, &owner);
    }
    if let Some(session) = context.session.current() {
        let platform = context.services.device().await.map_err(host_refusal)?.platform;
        // Sur le mobile, la réserve du compte (un secret) ne survit pas à son serveur.
        if platform == Platform::Mobile {
            let _ = crate::family::picker_door::forget_profile_for_logout(context).await;
        }
        if let Some(server) = &session.server {
            farewell(context, server, platform).await;
        }
    }
    context.session.set_pending(None);
    store::forget_server(context).await.map_err(host_refusal)?;
    install(context, None);
    Ok(())
}

//! Le jumelage par IDENTIFIANT ET MOT DE PASSE — porté à l'identique de
//! `pairWithPassword` (tv-core `session/passwordPairing.ts`, qui reste pour le
//! banc de compatibilité du serveur). Rien de neuf côté serveur, trois routes
//! publiées :
//! 1. `POST /api/auth/login` : le jeton Jellyfin de CONNEXION ;
//! 2. `POST /api/pair/tv-token`, porté par lui : le jeton d'APPAREIL ;
//! 3. `POST /api/auth/logout`, porté par lui : le serveur le révoque chez
//!    Jellyfin, sauf s'il est devenu celui de la TV — attendu, sans effet sur
//!    l'issue.
//!
//! Aucun cookie n'est envoyé ni gardé (le serveur lit le cookie AVANT
//! l'en-tête : gardé, il aurait authentifié la TV par le jeton de connexion,
//! même déjumelée). Le mot de passe ne sert qu'au corps de la connexion : ni
//! rangé, ni journalisé, ni dans une adresse.

use serde_json::{Value, json};

use super::super::direct::AuthResult;
use super::super::server;
use super::super::state::SessionView;
use super::super::store::{self, KEY_SERVER_URL};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HostError, HttpRequest, HttpResponse};
use crate::net::normalize_base_url;

/// Le délai d'un appel du jumelage (celui de `pairingTransport.ts`).
const REQUEST_TIMEOUT_MS: u32 = 15_000;

pub const LOGIN_PATH: &str = "/api/auth/login";
pub const TV_TOKEN_PATH: &str = "/api/pair/tv-token";
pub const LOGOUT_PATH: &str = "/api/auth/logout";

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// Le verdict d'une connexion refusée (`classifyLoginStatus`).
pub fn login_refusal(status: u16) -> &'static str {
    match status {
        401 => "invalid_credentials",
        // Jellyfin refuse le compte (désactivé, bloqué, accès interdits) : le serveur traduit son 403.
        400 => "account_refused",
        429 => "too_many_attempts",
        502 | 503 => "jellyfin_unavailable",
        _ => "server_error",
    }
}

/// Le verdict d'une demande de jeton d'appareil refusée (`classifyTvTokenStatus`).
pub fn tv_token_refusal(status: u16) -> &'static str {
    if status == 429 {
        "too_many_pairings"
    } else {
        "server_error"
    }
}

async fn post(
    context: &CoreContext,
    url: String,
    bearer: Option<&str>,
    body: Option<&Value>,
) -> Result<HttpResponse, Refusal> {
    let mut request = HttpRequest::post(url).timeout(REQUEST_TIMEOUT_MS).credentials(false);
    if let Some(token) = bearer {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    if let Some(body) = body {
        request = request.json(body);
    }
    context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))
}

/// Le jeton de connexion et le compte d'une connexion réussie.
fn read_login(response: &HttpResponse) -> Option<(String, String, String)> {
    let body: Value = response.json()?;
    let token = body.get("AccessToken")?.as_str().filter(|token| !token.is_empty())?;
    let user = body.get("User")?;
    let id = user.get("Id")?.as_str().filter(|id| !id.is_empty())?;
    let name = user.get("Name")?.as_str()?;
    Some((token.to_owned(), id.to_owned(), name.to_owned()))
}

fn read_device_token(response: &HttpResponse) -> Option<String> {
    let body: Value = response.json()?;
    body.get("token")?
        .as_str()
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
}

/// `tvServer/pairPassword` : la TV en sort JUMELÉE (session serveur au jeton
/// d'appareil, rangée sous les clés d'aujourd'hui), comme par un code.
pub async fn pair_with_password(
    context: &CoreContext,
    server_url: Option<&str>,
    username: &str,
    password: &str,
) -> Result<SessionView, Refusal> {
    let server_url = match server_url.map(normalize_base_url).filter(|url| !url.is_empty()) {
        Some(url) => url.to_owned(),
        None => context
            .services
            .store
            .get(KEY_SERVER_URL)
            .await
            .map_err(host_refusal)?
            .filter(|url| !url.is_empty())
            .ok_or(Refusal("no_server_url"))?,
    };
    let device = context.services.device().await.map_err(host_refusal)?;
    // La GRAINE, jamais l'identité adoptée : le serveur en dérive celle du jeton.
    let seed = store::device_seed(context).await.map_err(host_refusal)?;
    let body = json!({
        "username": username, "password": password,
        "deviceId": seed, "client": device.client_name, "device": device.device_name,
    });
    let login = post(context, format!("{server_url}{LOGIN_PATH}"), None, Some(&body)).await?;
    if !login.is_success() {
        return Err(Refusal(login_refusal(login.status)));
    }
    let (login_token, user_id, user_name) = read_login(&login).ok_or(Refusal("server_unreadable"))?;

    let device_token = match post(
        context,
        format!("{server_url}{TV_TOKEN_PATH}"),
        Some(&login_token),
        None,
    )
    .await
    {
        Err(refusal) => Err(refusal),
        Ok(response) if !response.is_success() => Err(Refusal(tv_token_refusal(response.status))),
        Ok(response) => read_device_token(&response).ok_or(Refusal("server_unreadable")),
    };
    // Le jeton de connexion n'a plus d'usage : jumelage fait ou manqué, il est rendu.
    let _ = post(context, format!("{server_url}{LOGOUT_PATH}"), Some(&login_token), None).await;
    let device_token = device_token?;

    let auth = AuthResult {
        user: json!({ "Id": user_id, "Name": user_name }),
        access_token: device_token,
        server_id: None,
    };
    server::open(context, &server_url, auth).await
}

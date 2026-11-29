//! Les appels de l'assistant (`/api/setup/*`) — portage de
//! `apps/web/src/components/setupWizard/setupApi.ts`. Le contrat du serveur
//! est GELÉ : mêmes routes, mêmes corps, même en-tête.
//!
//! La session d'assistant voyage dans l'en-tête `X-Tentacle-Setup`, jamais un
//! cookie ; elle vit dans la mémoire du cœur (le Worker du web n'a pas de
//! `sessionStorage`). Un refus ne dit qu'un code d'une liste FERMÉE — jamais
//! un message du serveur ni de la pile réseau.

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, HttpRequest};
use crate::session::{TentacleAccess, TentacleClient};

/// L'en-tête de la session d'assistant (`SETUP_HEADER`).
pub const SETUP_HEADER: &str = "X-Tentacle-Setup";

/// Les codes du serveur (`SetupErrorCode`), plus ceux que le client constate
/// seul : `network` (le serveur ne répond pas), `server_outdated` (un serveur
/// d'avant le parcours).
pub const KNOWN_CODES: [&str; 34] = [
    "setup_closed",
    "session_required",
    "code_required",
    "setup_in_progress",
    "invalid_token",
    "rate_limited",
    "invalid_input",
    "db_unreachable",
    "jf_invalid_url",
    "jf_forbidden_address",
    "jf_localhost_in_docker",
    "jf_unreachable",
    "jf_timeout",
    "jf_tls_invalid",
    "jf_not_jellyfin",
    "jf_incompatible_version",
    "jf_not_blank",
    "jf_bad_credentials",
    "jf_not_admin",
    "jf_api_key_invalid",
    "jf_api_key_failed",
    "jf_startup_failed",
    "jf_path_not_found",
    "jf_library_failed",
    "jf_not_configured",
    "jf_claim_pending",
    "jf_sibling_elsewhere",
    "step_refused",
    "host_unavailable",
    "internal",
    "tmdb_key_invalid",
    "tmdb_unreachable",
    "network",
    "server_outdated",
];

/// Le code d'un refus du serveur : connu, sinon déduit du statut.
pub fn refusal_code(status: u16, body: Option<&Value>) -> &'static str {
    let said = body.and_then(|body| body.get("error")).and_then(Value::as_str);
    if let Some(known) = said.and_then(|code| KNOWN_CODES.iter().find(|known| **known == code)) {
        return known;
    }
    match status {
        429 => "rate_limited",
        404 => "setup_closed",
        _ => "internal",
    }
}

/// Où joindre le serveur, et la session ouverte.
#[derive(Clone, Debug, Default)]
pub struct SetupLink {
    /// Vide : la page est servie par le serveur lui-même (même origine).
    pub server_url: String,
    pub session: Option<String>,
    /// `code` ou `local` : un rechargement garde le même nombre d'écrans.
    pub via: Option<&'static str>,
}

/// Un appel de l'assistant. `with_session` : joindre l'en-tête de session.
pub struct SetupCall<'a> {
    pub method: HttpMethod,
    pub path: &'a str,
    pub query: &'a [(&'a str, &'a str)],
    pub body: Option<&'a Value>,
    pub with_session: bool,
    /// `/complete` : le cookie de connexion revient avec la réponse.
    pub with_credentials: bool,
}

impl<'a> SetupCall<'a> {
    pub fn get(path: &'a str) -> Self {
        Self {
            method: HttpMethod::Get,
            path,
            query: &[],
            body: None,
            with_session: true,
            with_credentials: false,
        }
    }

    pub fn post(path: &'a str, body: Option<&'a Value>) -> Self {
        Self {
            method: HttpMethod::Post,
            body,
            ..Self::get(path)
        }
    }
}

/// Envoie un appel et rend son JSON (ou `null` s'il n'y en a pas).
pub async fn call(context: &CoreContext, link: &SetupLink, call: SetupCall<'_>) -> Result<Value, Refusal> {
    let access = TentacleAccess {
        server_url: link.server_url.clone(),
        token: None,
        with_credentials: call.with_credentials,
    };
    let client = TentacleClient::new(context, access);
    let path = format!("/api/setup{}", call.path);
    let mut request: HttpRequest = client.request(call.method, &path, call.query);
    if call.with_session
        && let Some(session) = &link.session
    {
        request = request.header(SETUP_HEADER, session.clone());
    }
    if let Some(body) = call.body {
        request = request.json(body);
    }
    let response = context.host.http.send(request).await.map_err(|_| Refusal("network"))?;
    let json = response.json::<Value>();
    if !response.is_success() {
        return Err(Refusal(refusal_code(response.status, json.as_ref())));
    }
    Ok(json.unwrap_or(Value::Null))
}

/// `GET /context` : un serveur d'avant le parcours ne dit pas `flow` — sans
/// lui, l'assistant ne saurait que deviner.
pub async fn read_context(context: &CoreContext, link: &SetupLink) -> Result<Value, Refusal> {
    let value = call(context, link, SetupCall::get("/context")).await?;
    if value.get("flow").is_some_and(Value::is_object) {
        Ok(value)
    } else {
        Err(Refusal("server_outdated"))
    }
}

/// Les appels SANS effet sur l'état de l'assistant : une liste FERMÉE
/// (`setupApi` d'`apps/web`). Le nom traverse la porte.
pub fn simple_call(name: &str) -> Option<(HttpMethod, &'static str)> {
    use HttpMethod::{Get, Post};
    Some(match name {
        "probe" => (Post, "/jellyfin/probe"),
        "discover" => (Get, "/jellyfin/discover"),
        "prepare" => (Post, "/jellyfin/prepare"),
        "verify" => (Post, "/jellyfin/verify"),
        "initialize" => (Post, "/jellyfin/initialize"),
        "connect" => (Post, "/jellyfin/connect"),
        "browse" => (Get, "/jellyfin/browse"),
        "libraries" => (Get, "/jellyfin/libraries"),
        "createLibraries" => (Post, "/jellyfin/libraries"),
        "startSegments" => (Post, "/jellyfin/segments"),
        "segmentsStatus" => (Get, "/jellyfin/segments"),
        "recommended" => (Get, "/jellyfin/recommended"),
        "applyAdvice" => (Post, "/jellyfin/recommended"),
        "localJellyfin" => (Get, "/jellyfin/local"),
        "installJellyfin" => (Post, "/jellyfin/install"),
        "installStatus" => (Get, "/jellyfin/install"),
        "startJellyfin" => (Post, "/jellyfin/start"),
        "pickFolder" => (Post, "/jellyfin/pick-folder"),
        _ => return None,
    })
}

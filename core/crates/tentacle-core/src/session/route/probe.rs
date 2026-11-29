//! LA SONDE — Jellyfin est-il joignable d'ici, à l'une des adresses que le
//! serveur publie, est-ce bien LE Jellyfin de la session, et le compte peut-il
//! s'y passer du relais ?
//!
//! Le jeton ne part qu'APRÈS que l'adresse s'est présentée sous l'identifiant
//! du Jellyfin de la session (`/System/Info/Public`, sans jeton). Une seule
//! tentative par adresse, au délai court : la sonde ne doit jamais retenir
//! l'app, et rien d'elle ne compte vers la fin de session (aucun guet des 401).

use serde_json::Value;

use super::JellyfinRouteReason;
use super::rules::{eligibility, restriction};
use crate::context::CoreContext;
use crate::host::{HttpRequest, HttpResponse};
use crate::jellyfin::auth_header;
use crate::net::build_url;
use crate::session::Session;
use crate::session::server_info::parse_public_info;

/// Ce qu'une adresse de la sonde attend au plus, par requête.
pub const PROBE_TIMEOUT_MS: u32 = 4_000;

/// Ce que la sonde décide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Parler à Jellyfin à cette adresse.
    Direct(String),
    /// Rester sur le relais, pour cette raison.
    Relay(JellyfinRouteReason),
}

/// Ce qu'une adresse a donné.
enum Candidate {
    Ready,
    /// Le compte porte une restriction que Jellyfin ne tient pas seul.
    Held,
    /// C'est bien le Jellyfin de la session, mais il refuse le jeton.
    Refused,
    /// Muet, en démarrage, ou un AUTRE Jellyfin.
    Unreachable,
}

/// Décide la route d'une session AVEC serveur.
pub async fn probe(context: &CoreContext, session: &Session, candidates: &[String]) -> Outcome {
    // L'hôte ne dit pas qui il est : le relais, sans relancer de sonde — la
    // route se revoit au prochain changement de réseau ou de session.
    let platform = match context.services.device().await {
        Ok(device) => device.platform,
        Err(_) => return Outcome::Relay(JellyfinRouteReason::Probing),
    };
    if let Err(reason) = eligibility(platform, session.jellyfin.token.as_deref()) {
        return Outcome::Relay(reason);
    }
    if candidates.is_empty() {
        return Outcome::Relay(JellyfinRouteReason::NoAddress);
    }
    for base_url in candidates {
        match try_candidate(context, session, base_url).await {
            Candidate::Ready => return Outcome::Direct(base_url.clone()),
            Candidate::Held => return Outcome::Relay(JellyfinRouteReason::RestrictedAccount),
            Candidate::Refused => return Outcome::Relay(JellyfinRouteReason::TokenRefused),
            Candidate::Unreachable => {}
        }
    }
    Outcome::Relay(JellyfinRouteReason::Unreachable)
}

async fn send(context: &CoreContext, request: HttpRequest) -> Option<HttpResponse> {
    let request = request.header("Accept", "application/json").timeout(PROBE_TIMEOUT_MS);
    context.host.http.send(request).await.ok()
}

/// Deux identifiants Jellyfin égaux, quelle que soit leur écriture (casse, tirets).
fn same_id(a: &str, b: &str) -> bool {
    let plain = |id: &str| {
        id.chars()
            .filter(|c| *c != '-')
            .collect::<String>()
            .to_ascii_lowercase()
    };
    plain(a) == plain(b)
}

async fn try_candidate(context: &CoreContext, session: &Session, base_url: &str) -> Candidate {
    let none: [(&str, &str); 0] = [];
    // 1. Qui répond à cette adresse ? Sans jeton.
    let Some(public) = send(
        context,
        HttpRequest::get(build_url(base_url, "/System/Info/Public", &none)),
    )
    .await
    else {
        return Candidate::Unreachable;
    };
    let Some(id) = public
        .is_success()
        .then(|| parse_public_info(&public.body).ok())
        .flatten()
        .and_then(|info| info.id)
    else {
        return Candidate::Unreachable;
    };
    if session
        .server_id
        .as_deref()
        .is_some_and(|expected| !same_id(expected, &id))
    {
        return Candidate::Unreachable;
    }

    // 2. Le compte, vu par ce Jellyfin, avec le jeton de la session.
    let token = session.jellyfin.token.as_deref();
    let me = HttpRequest::get(build_url(base_url, "/Users/Me", &none))
        .header("Authorization", auth_header(&session.jellyfin.identity, token));
    let Some(response) = send(context, me).await else {
        return Candidate::Unreachable;
    };
    if matches!(response.status, 401 | 403) {
        return Candidate::Refused;
    }
    let Some(user) = response.is_success().then(|| response.json::<Value>()).flatten() else {
        return Candidate::Unreachable;
    };
    // Un autre compte derrière ce jeton : ce n'est pas la session.
    let user_id = user.get("Id").and_then(Value::as_str).unwrap_or_default();
    if !same_id(user_id, &session.user.id) {
        return Candidate::Unreachable;
    }
    match restriction(user.get("Policy")) {
        Some(_) => Candidate::Held,
        None => Candidate::Ready,
    }
}

//! « JUMELER VOTRE TV » AVEC UN SERVEUR TENTACLE, côté compte — `pages/PairDevice.tsx` du bureau
//! d'avant : le code de quatre caractères qu'affiche la TV, confirmé d'abord sur CE serveur
//! (`POST /api/pair/device/confirm` : la TV l'a demandé ici), sinon au relais public
//! (`PAIRING_RELAY_URL` › `/confirm`) avec un jeton de TV (`POST /api/pair/tv-token`), l'adresse du
//! serveur que la TV gravera (`pairing_server_url`) et le compte. Sans serveur, une TV se jumelle
//! par Quick Connect (`approve_code`).
//!
//! L'adresse donnée à la TV (`pairingServerUrl.ts`, règle commune) : celle que le serveur ANNONCE
//! (`/api/config` › `publicUrl`), sinon celle par laquelle ce client le joint — jamais une adresse
//! qu'une TV ne joindrait pas (autre chose que http(s), la machine elle-même).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::access::account_connect_refusal_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, HttpRequest};
use crate::net::build_url;

/// Les caractères d'un code de jumelage du serveur.
pub const PAIR_CODE_LENGTH: usize = 4;

/// Ce qu'est devenu le code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PairTvOutcome {
    /// Jumelée : la TV se connecte à sa prochaine relecture.
    Paired,
    /// Quatre lettres ou chiffres attendus.
    BadCode,
    /// Ni ce serveur ni le relais n'attendent ce code (faux, expiré, déjà pris).
    InvalidCode,
    /// Le serveur refuse ce compte (désactivé, hors plage, trop de sessions) : son code de la
    /// liste fermée (`accountAccess:refusals.<code>`) et le maximum fixé, s'il y en a un.
    Refused { code: String, max_sessions: Option<f64> },
    /// Aucune adresse qu'une TV puisse joindre (`PairingLockedNotice`).
    NoAddress,
    /// Le relais n'a pas répondu, ou a refusé autrement.
    RelayFailed,
}

/// L'adresse débarrassée de ses `/` finaux, si une TV peut la joindre (`reachableServerUrl`).
pub fn reachable_server_url(raw: &str) -> Option<String> {
    let url = raw.trim().trim_end_matches('/');
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') || authority.chars().any(char::is_whitespace) {
        return None;
    }
    let (host, port) = match authority.strip_prefix('[') {
        Some(inner) => {
            let (host, after) = inner.split_once(']')?;
            (host, after.strip_prefix(':'))
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        },
    };
    if let Some(port) = port {
        let number: u32 = port.parse().ok().filter(|_| (1..=5).contains(&port.len()))?;
        if !(1..=65_535).contains(&number) {
            return None;
        }
    }
    (!host.is_empty() && !is_loopback(host)).then(|| url.to_owned())
}

fn is_loopback(host: &str) -> bool {
    let bare = host.trim_end_matches('.').to_ascii_lowercase();
    if bare == "localhost" || bare.ends_with(".localhost") || matches!(bare.as_str(), "::1" | "0.0.0.0" | "::") {
        return true;
    }
    let parts: Vec<&str> = bare.split('.').collect();
    parts.len() == 4
        && parts[0] == "127"
        && parts
            .iter()
            .all(|part| (1..=3).contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit()))
}

/// L'adresse à donner à la TV (`pairingServerUrl`) ; rien : aucune qu'elle puisse joindre.
pub fn pairing_server_url(advertised: Option<&str>, client: Option<&str>) -> Option<String> {
    advertised
        .and_then(reachable_server_url)
        .or_else(|| client.and_then(reachable_server_url))
}

/// L'adresse de jumelage de la session (`fetchPairingServerUrl`) : un `/api/config` muet n'en
/// décide pas — l'adresse du client vaut encore.
pub async fn pairing_address(context: &CoreContext) -> Result<Option<String>, Refusal> {
    let server = context.tentacle()?;
    let client_url = server.access().server_url.clone();
    let none: [(&str, &str); 0] = [];
    let request = HttpRequest::new(HttpMethod::Get, build_url(&client_url, "/api/config", &none));
    let advertised = match context.host.http.send(request).await {
        Ok(response) if response.is_success() => response
            .json::<Value>()
            .and_then(|config| config.get("publicUrl").and_then(Value::as_str).map(str::to_owned)),
        _ => None,
    };
    Ok(pairing_server_url(advertised.as_deref(), Some(&client_url)))
}

/// Le code tel que le serveur l'attend (`[A-Z0-9]`, quatre), ou rien.
fn normalized(code: &str) -> Option<String> {
    let code: String = code
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_uppercase();
    (code.len() == PAIR_CODE_LENGTH && code.chars().all(|c| c.is_ascii_alphanumeric())).then_some(code)
}

fn refused(body: &[u8]) -> Option<PairTvOutcome> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let refusal = account_connect_refusal_of(&value)?;
    Some(PairTvOutcome::Refused {
        code: refusal.code.to_owned(),
        max_sessions: refusal.max_sessions,
    })
}

/// `accounts/pairTv`.
pub async fn pair_tv(context: &CoreContext, code: &str) -> Result<PairTvOutcome, Refusal> {
    let Some(code) = normalized(code) else {
        return Ok(PairTvOutcome::BadCode);
    };
    let server = context.tentacle()?;
    // 1) Le code demandé à CE serveur (configuration manuelle de la TV).
    let request = server
        .request(HttpMethod::Post, "/api/pair/device/confirm", &[])
        .json(&json!({ "code": code }));
    if let Ok(response) = context.host.http.send(request).await {
        if response.is_success() {
            return Ok(PairTvOutcome::Paired);
        }
        if let Some(refusal) = refused(&response.body) {
            return Ok(refusal);
        }
    }
    // 2) Le relais public : un jeton de TV, l'adresse que la TV gravera, le compte.
    let Some(server_url) = pairing_address(context).await? else {
        return Ok(PairTvOutcome::NoAddress);
    };
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let token = match context
        .host
        .http
        .send(server.request(HttpMethod::Post, "/api/pair/tv-token", &[]))
        .await
    {
        Ok(response) if response.is_success() => response
            .json::<Value>()
            .and_then(|answer| answer.get("token").and_then(Value::as_str).map(str::to_owned)),
        Ok(response) => return Ok(refused(&response.body).unwrap_or(PairTvOutcome::RelayFailed)),
        Err(_) => None,
    };
    let Some(token) = token else {
        return Ok(PairTvOutcome::RelayFailed);
    };
    let none: [(&str, &str); 0] = [];
    let body = json!({
        "code": code,
        "serverUrl": server_url,
        "token": token,
        "user": { "id": session.user.id, "name": session.user.name },
    });
    let relay = HttpRequest::new(
        HttpMethod::Post,
        build_url(crate::session::PAIRING_RELAY_URL, "/confirm", &none),
    )
    .json(&body);
    Ok(match context.host.http.send(relay).await {
        Ok(response) if response.is_success() => PairTvOutcome::Paired,
        Ok(response) if matches!(response.status, 404 | 409 | 410) => PairTvOutcome::InvalidCode,
        _ => PairTvOutcome::RelayFailed,
    })
}

#[cfg(test)]
#[path = "pair_server_tests.rs"]
mod tests;

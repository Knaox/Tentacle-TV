//! LA CONNEXION RAPIDE PAR LE RELAIS (`relay/src/v2/`) — quand l'appareil ne
//! connaît aucun serveur : le relais lui donne un code de huit signes, et, une
//! fois la demande validée, les ADRESSES du serveur de celui qui valide. Rien
//! d'autre n'y passe : la session se retire ensuite directement chez ce serveur
//! (`deliver.rs`), avec un secret que le relais n'a jamais vu.
//!
//! L'appareil tire DEUX secrets : celui du retrait (pour le serveur) et la clé
//! de relève (pour le relais) ; le relais n'en reçoit que les empreintes.
//!
//! 1. `POST /v2/requests { verifier, pollVerifier, kind, deviceName, key? }` → `{ code, expiresIn }` ;
//! 2. `POST /v2/requests/poll { code, pollKey }` → `pending`, puis `answered` + `{ serverId, addresses }` ;
//! 3. la première adresse où CE serveur répond (`/api/config` → `serverId`), puis le relevé chez lui.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::codes::{RapidVia, base64url, build_link, verifier_of};
use super::deliver::answers_as;
use super::start::{Attempt, CLAIM_WINDOW_S, CODE_LIFETIME_S, DEFAULT_INTERVAL_S, emit, kind_of, shown_name, watch};
use super::{RapidCode, RapidState};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{DeviceInfo, HttpRequest};
use crate::net::normalize_base_url;
use crate::session::PAIRING_RELAY_URL;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Created {
    code: String,
    expires_in: Option<u32>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Polled {
    status: String,
    server_id: Option<String>,
    #[serde(default)]
    addresses: Vec<String>,
}

/// `rapid/start` sans adresse de serveur : le code vient du relais.
pub(super) async fn start(context: &CoreContext, device: &DeviceInfo, attempt: Attempt) -> Result<RapidCode, Refusal> {
    let poll_key = base64url(&context.random.bytes::<32>());
    let mut body = json!({
        "verifier": attempt.verifier,
        "pollVerifier": verifier_of(&poll_key),
        "kind": kind_of(device.platform),
        "deviceName": shown_name(device),
    });
    if let Some(key) = attempt.key_text() {
        body["key"] = json!(key);
    }
    let request = HttpRequest::post(format!("{PAIRING_RELAY_URL}/v2/requests"))
        .json(&body)
        .timeout(context.net.request_timeout_ms());
    let response = match context.host.http.send(request).await {
        Ok(response) => response,
        Err(_) => return Err(Refusal("rapid_relay_unavailable")),
    };
    if !response.is_success() {
        return Err(Refusal(if response.status == 429 {
            "rapid_rate_limited"
        } else {
            // Un relais d'avant (sans `/v2`), ou en panne : l'adresse se tapera.
            "rapid_relay_unavailable"
        }));
    }
    let created: Created = response.json().ok_or(Refusal("rapid_relay_unavailable"))?;
    let expires_in = created.expires_in.unwrap_or(CODE_LIFETIME_S).min(CODE_LIFETIME_S);
    // Aucun serveur connu par le relais : le lien au schéma de l'app (jamais le site).
    let link = build_link(None, &created.code, attempt.key_text().as_deref(), None);

    let background = context.clone();
    let code = created.code.clone();
    let task = context.tasks.spawn(async move {
        let state = follow(&background, &code, &poll_key, &attempt, expires_in).await;
        emit(&background, state);
    });
    context.session.set_pending(Some(task));
    Ok(RapidCode {
        code: created.code,
        via: RapidVia::Relay,
        expires_in,
        server_name: None,
        qr: super::qr::encode(&link),
        link,
    })
}

/// Relève le relais jusqu'aux adresses du serveur, puis retire la session chez lui.
async fn follow(context: &CoreContext, code: &str, poll_key: &str, attempt: &Attempt, expires_in: u32) -> RapidState {
    let deadline = context.host.clock.monotonic_ms() + u64::from(expires_in) * 1_000;
    let (server_id, addresses) = loop {
        context.timers.wait(u64::from(DEFAULT_INTERVAL_S) * 1_000).await;
        let request = HttpRequest::post(format!("{PAIRING_RELAY_URL}/v2/requests/poll"))
            .json(&json!({ "code": code, "pollKey": poll_key }))
            .timeout(context.net.request_timeout_ms());
        if let Ok(response) = context.host.http.send(request).await {
            // Le relais ne connaît plus ce code : expiré.
            if response.status == 404 {
                return RapidState::Expired;
            }
            if let Some(polled) = response.json::<Polled>().filter(|_| response.is_success())
                && polled.status == "answered"
                && let Some(server_id) = polled.server_id
            {
                break (server_id, polled.addresses);
            }
        }
        if context.host.clock.monotonic_ms() >= deadline {
            return RapidState::Expired;
        }
    };
    // Une adresse n'est retenue que si le serveur ANNONCÉ y répond.
    for address in addresses.iter().take(4) {
        if answers_as(context, address, &server_id).await {
            let server_url = normalize_base_url(address).to_owned();
            let deadline = context.host.clock.monotonic_ms() + u64::from(CLAIM_WINDOW_S) * 1_000;
            return watch(context, &server_url, attempt, 1, deadline).await;
        }
    }
    RapidState::Failed
}

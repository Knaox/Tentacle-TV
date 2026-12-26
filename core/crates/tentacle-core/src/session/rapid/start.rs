//! LA DEMANDE d'une connexion rapide, côté nouvel appareil : un secret tiré
//! ici (seule son empreinte part), une clé publique si l'hôte sait sceller, le
//! code reçu du SERVEUR — ou du relais quand aucune adresse n'est donnée
//! (`relay.rs`) —, puis le relevé jusqu'à la validation, le refus ou l'expiration.
//!
//! 1. `POST /api/quick-connect/initiate { kind, deviceName, …, verifier, key? }`
//!    → `{ code, expiresIn, interval, serverId, serverName }` ;
//! 2. `POST /api/quick-connect/claim { secret }`, toutes les `interval` secondes
//!    → `pending`, `denied`, `expired`, ou la session (`deliver.rs`).
//!
//! Le secret ne s'écrit nulle part et ne voyage que dans le CORPS du relevé.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::codes::{RapidVia, base64url, build_link, verifier_of};
use super::deliver::{self, Claimed};
use super::{RapidCode, RapidEvent, RapidState, relay};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{DeviceInfo, HttpRequest, Platform, SealKey};
use crate::net::normalize_base_url;

/// La durée de vie d'un code, puis le temps laissé pour retirer une session validée.
pub(super) const CODE_LIFETIME_S: u32 = 300;
pub(super) const CLAIM_WINDOW_S: u32 = 120;
pub(super) const DEFAULT_INTERVAL_S: u32 = 2;

/// Ce que TOUT nouvel appareil dépose chez le serveur, qu'il affiche son code (`initiate`) ou qu'il lise celui
/// d'un appareil connecté (`join`) : qui il est, l'empreinte de son secret, sa clé publique.
pub(super) async fn deposit(context: &CoreContext, device: &DeviceInfo, attempt: &Attempt) -> Result<Value, Refusal> {
    let seed = super::super::store::device_seed(context)
        .await
        .map_err(|error| Refusal(error.code()))?;
    let mut body = json!({
        "kind": kind_of(device.platform),
        "deviceName": shown_name(device),
        "client": device.client_name,
        "deviceId": seed,
        "version": device.app_version,
        "verifier": attempt.verifier,
    });
    if let Some(key) = attempt.key_text() {
        body["key"] = json!(key);
    }
    Ok(body)
}

/// Ce qu'une tentative garde pour elle : jamais écrit, jamais journalisé.
pub(super) struct Attempt {
    pub secret: String,
    pub verifier: String,
    /// La clé publique tirée par l'hôte ; avec elle, la session n'est acceptée que scellée.
    pub key: Option<SealKey>,
}

impl Attempt {
    pub fn new(context: &CoreContext) -> Self {
        let secret = base64url(&context.random.bytes::<32>());
        Self {
            verifier: verifier_of(&secret),
            secret,
            key: context.host.sealing.as_ref().and_then(|sealing| sealing.new_key()),
        }
    }

    pub fn key_text(&self) -> Option<String> {
        self.key.as_ref().map(|key| base64url(key))
    }
}

/// La sorte d'appareil : elle décide de ce que le serveur remet (une TV : sa
/// session d'appareil ; les autres : une session de compte).
pub(super) fn kind_of(platform: Platform) -> &'static str {
    match platform {
        Platform::Tv => "tv",
        Platform::Mobile => "mobile",
        Platform::Desktop => "desktop",
        Platform::Web | Platform::Server => "web",
    }
}

/// Le nom montré à qui valide : celui de l'appareil, 64 signes au plus.
pub(super) fn shown_name(device: &DeviceInfo) -> String {
    let name = if device.device_name.trim().is_empty() {
        &device.client_name
    } else {
        &device.device_name
    };
    name.trim().chars().take(64).collect()
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Initiated {
    code: String,
    expires_in: Option<u32>,
    interval: Option<u32>,
    server_id: Option<String>,
    server_name: Option<String>,
}

/// Le refus d'une demande, d'après le statut et le code du serveur.
fn initiate_refusal(status: u16, body: &[u8]) -> Refusal {
    let error = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(str::to_owned));
    Refusal(match (status, error.as_deref()) {
        (_, Some("disabled")) => "rapid_disabled",
        (_, Some("account_sessions_unavailable")) => "rapid_account_unavailable",
        (429, _) | (_, Some("too_many_requests")) => "rapid_rate_limited",
        // Un serveur d'avant (ou sans la capacité) : la route n'existe pas.
        (404, _) => "rapid_unavailable",
        _ => "server_error",
    })
}

/// `rapid/start` — rend le code à afficher ; son relevé part en tâche de fond.
pub async fn start(context: &CoreContext, server_url: Option<&str>) -> Result<RapidCode, Refusal> {
    let device = context.services.device().await.map_err(|error| Refusal(error.code()))?;
    let attempt = Attempt::new(context);
    let Some(server_url) = server_url.map(normalize_base_url).filter(|url| !url.is_empty()) else {
        return relay::start(context, &device, attempt).await;
    };
    let server_url = server_url.to_owned();
    let body = deposit(context, &device, &attempt).await?;
    let request = HttpRequest::post(format!("{server_url}/api/quick-connect/initiate"))
        .json(&body)
        .timeout(context.net.request_timeout_ms());
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(initiate_refusal(response.status, &response.body));
    }
    let initiated: Initiated = response.json().ok_or(Refusal("server_unreadable"))?;
    let expires_in = initiated.expires_in.unwrap_or(CODE_LIFETIME_S).min(CODE_LIFETIME_S);
    let interval = initiated.interval.unwrap_or(DEFAULT_INTERVAL_S).clamp(1, 30);
    // L'adresse du serveur dans le QR (I-14) : son lien public en HTTPS, sinon celle-ci.
    let config = super::offer::server_config(context, &server_url).await;
    let address = super::offer::link_address(&server_url, config.as_ref());
    let link = build_link(
        Some(&address),
        &initiated.code,
        attempt.key_text().as_deref(),
        initiated.server_id.as_deref(),
    );

    let background = context.clone();
    let task = context.tasks.spawn(async move {
        let deadline = background.host.clock.monotonic_ms() + u64::from(expires_in + CLAIM_WINDOW_S) * 1_000;
        let state = watch(&background, &server_url, &attempt, interval, deadline).await;
        emit(&background, state);
    });
    context.session.set_pending(Some(task));
    Ok(RapidCode {
        code: initiated.code,
        via: RapidVia::Server,
        expires_in,
        server_name: initiated.server_name.filter(|name| !name.trim().is_empty()),
        qr: super::qr::encode(&link),
        link,
    })
}

/// Relève la demande chez le serveur jusqu'à son issue. Une panne passagère ne
/// compte pas : le relevé suivant redemande.
pub(super) async fn watch(
    context: &CoreContext,
    server_url: &str,
    attempt: &Attempt,
    interval_s: u32,
    deadline_ms: u64,
) -> RapidState {
    let mut interval_s = interval_s;
    loop {
        context.timers.wait(u64::from(interval_s) * 1_000).await;
        match deliver::claim(context, server_url, attempt).await {
            Some(Claimed::Pending(next)) => interval_s = next.unwrap_or(interval_s).clamp(1, 30),
            Some(Claimed::Denied) => return RapidState::Denied,
            Some(Claimed::Expired) => return RapidState::Expired,
            Some(Claimed::Broken) => return RapidState::Failed,
            Some(Claimed::Delivered(delivered)) => return deliver::adopt(context, server_url, delivered).await,
            None => {}
        }
        if context.host.clock.monotonic_ms() >= deadline_ms {
            return RapidState::Expired;
        }
    }
}

pub(super) fn emit(context: &CoreContext, state: RapidState) {
    context.events.emit(&Event::Rapid(RapidEvent::State { state }));
}

//! LE JUMELAGE DE LA TV — la TV affiche un code, le compte le confirme depuis
//! son téléphone ou le web ; elle reçoit alors un jeton d'APPAREIL. Exactement
//! comme aujourd'hui (`usePairingCode`, `usePairingFlow`).
//!
//! Deux chemins :
//! - le RELAIS (`pair.tentacletv.app`) : la TV ne connaît pas encore son
//!   serveur — la confirmation apporte son adresse, le jeton et le compte ;
//! - le SERVEUR, quand son adresse est connue : `POST /api/pair/device/generate`,
//!   puis `GET /api/pair/device/status/:code`, sans authentification.
//!
//! Le code vit cinq minutes et se relève toutes les trois secondes. La Famille
//! (échange du jeton, profils) vient ensuite, par son domaine.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::state::{Session, SessionMode, SessionUser};
use super::store::{self, KEY_SERVER_URL};
use super::{SessionEvent, install};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{HttpMethod, HttpRequest};
use crate::net::normalize_base_url;

/// Le relais de jumelage (`PAIRING_RELAY_URL`).
pub const PAIRING_RELAY_URL: &str = "https://pair.tentacletv.app";
/// La durée de vie d'un code affiché, relais comme serveur (`PAIRING_CODE_TTL`).
const CODE_LIFETIME_S: u32 = 300;
/// Le rythme du relevé (`refetchInterval`).
const POLL_INTERVAL_MS: u64 = 3_000;
/// La sonde du serveur apporté par le relais ne retient pas le succès.
const HEALTH_TIMEOUT_MS: u32 = 4_000;
/// Clés d'un ANCIEN jumelage : sans cette purge, son jeton Jellyfin pouvait
/// ressortir après un jumelage neuf.
const STALE_KEYS: [&str; 2] = ["tentacle_jellyfin_token", "tentacle_jellyfin_url"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PairingVia {
    Relay,
    Server,
}

/// Le code à afficher sur la TV.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PairingCode {
    pub code: String,
    /// Secondes avant expiration.
    pub expires_in: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PairingState {
    /// Le code a été confirmé : la session est ouverte (`session/changed` suit).
    Paired,
    /// Le code n'a pas été confirmé à temps.
    Expired,
    /// La confirmation est arrivée, mais la session n'a pas pu être gardée.
    Failed,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Generated {
    code: String,
    expires_in: Option<u32>,
}

#[derive(Serialize, Deserialize)]
struct PairedUser {
    id: String,
    name: String,
}

/// La réponse d'un relevé — relais (`serverUrl` en plus) ou serveur.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    status: String,
    server_url: Option<String>,
    token: Option<String>,
    user: Option<PairedUser>,
}

/// `session/pairStart` — demande un code et le rend ; son relevé part en
/// tâche de fond.
pub async fn start(
    context: &CoreContext,
    via: PairingVia,
    server_url: Option<&str>,
    device_name: Option<&str>,
) -> Result<PairingCode, Refusal> {
    let base = match via {
        PairingVia::Relay => PAIRING_RELAY_URL.to_owned(),
        PairingVia::Server => {
            let given = server_url.map(normalize_base_url).filter(|url| !url.is_empty());
            let known = match given {
                Some(url) => Some(url.to_owned()),
                None => context
                    .services
                    .store
                    .get(KEY_SERVER_URL)
                    .await
                    .map_err(|error| Refusal(error.code()))?
                    .filter(|url| !url.is_empty()),
            };
            known.ok_or(Refusal("no_server_url"))?
        }
    };
    let (generate, status_prefix) = match via {
        PairingVia::Relay => (HttpRequest::post(format!("{base}/generate")), format!("{base}/status/")),
        PairingVia::Server => {
            let name = match device_name {
                Some(name) => name.to_owned(),
                None => {
                    context
                        .services
                        .device()
                        .await
                        .map_err(|error| Refusal(error.code()))?
                        .device_name
                }
            };
            (
                HttpRequest::post(format!("{base}/api/pair/device/generate")).json(&json!({ "deviceName": name })),
                format!("{base}/api/pair/device/status/"),
            )
        }
    };
    let response = context
        .host
        .http
        .send(generate.timeout(context.net.request_timeout_ms()))
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(Refusal(if response.status == 429 {
            "pairing_rate_limited"
        } else {
            "pairing_unavailable"
        }));
    }
    let generated: Generated = response.json().ok_or(Refusal("server_unreadable"))?;
    let expires_in = generated.expires_in.unwrap_or(CODE_LIFETIME_S).min(CODE_LIFETIME_S);

    let background = context.clone();
    let status_url = format!("{status_prefix}{}", generated.code);
    let known_server = (via == PairingVia::Server).then_some(base);
    let task = context.tasks.spawn(async move {
        let state = watch(&background, &status_url, known_server, expires_in).await;
        background.events.emit(&Event::Session(SessionEvent::Pairing { state }));
    });
    context.session.set_pending(Some(task));
    Ok(PairingCode {
        code: generated.code,
        expires_in,
    })
}

/// Relève l'état du code jusqu'à sa confirmation ou son expiration. Une panne
/// passagère ne compte pas : le relevé suivant redemande.
async fn watch(context: &CoreContext, status_url: &str, known_server: Option<String>, expires_in: u32) -> PairingState {
    let deadline = context.host.clock.monotonic_ms() + u64::from(expires_in) * 1_000;
    loop {
        let request = HttpRequest::new(HttpMethod::Get, status_url).timeout(context.net.request_timeout_ms());
        if let Ok(response) = context.host.http.send(request).await
            && let Some(status) = response.json::<Status>().filter(|_| response.is_success())
        {
            match status.status.as_str() {
                "confirmed" => {
                    let server_url = known_server.clone().or(status.server_url);
                    if let (Some(server_url), Some(token), Some(user)) = (server_url, status.token, status.user) {
                        return adopt(context, &server_url, token, user).await;
                    }
                }
                "expired" => return PairingState::Expired,
                _ => {}
            }
        }
        if context.host.clock.monotonic_ms() >= deadline {
            return PairingState::Expired;
        }
        context.timers.wait(POLL_INTERVAL_MS).await;
    }
}

/// Le compte confirmé : la session s'écrit, sous les clés d'aujourd'hui.
async fn adopt(context: &CoreContext, server_url: &str, token: String, user: PairedUser) -> PairingState {
    let server_url = normalize_base_url(server_url).to_owned();
    // Sonde bornée : un serveur injoignable n'empêche pas le jumelage (le
    // réseau peut revenir) et ne retient pas le succès.
    let _ = context
        .host
        .http
        .send(HttpRequest::get(format!("{server_url}/api/health")).timeout(HEALTH_TIMEOUT_MS))
        .await;
    let store = &context.services.store;
    for key in STALE_KEYS {
        let _ = store.remove(key).await;
    }
    let Some(user) = SessionUser::from_json(json!({ "Id": user.id, "Name": user.name })) else {
        return PairingState::Failed;
    };
    let opened = async {
        store.set(KEY_SERVER_URL, &server_url).await?;
        let (jellyfin, server) = store::server_access(context, &server_url, Some(token)).await?;
        let session = Session {
            mode: SessionMode::Server,
            user,
            jellyfin,
            server: Some(server),
            server_id: None,
        };
        store::save(context, &session).await?;
        Ok::<Session, crate::host::HostError>(session)
    }
    .await;
    match opened {
        Ok(session) => {
            install(context, Some(session));
            PairingState::Paired
        }
        Err(_) => PairingState::Failed,
    }
}

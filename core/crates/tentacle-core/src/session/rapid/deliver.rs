//! LA REMISE de la session d'une connexion rapide : lire ce que `/claim` rend,
//! ouvrir le pli quand une clé a été donnée, vérifier que le serveur est bien
//! celui qui a scellé, puis ouvrir la session — celle d'un appareil (une TV,
//! comme après un jumelage) ou celle d'un compte (comme après un mot de passe).
//!
//! Une clé donnée à la demande → une session en CLAIR est refusée : seul le pli
//! prouve qu'elle vient du serveur auquel le téléphone a remis cette clé. Le
//! pli dit aussi les adresses que ce serveur se reconnaît ; la session ne
//! s'emploie qu'à l'une d'elles (un faux serveur placé au milieu n'en fait pas partie).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::RapidState;
use super::codes::base64url_decode;
use super::start::Attempt;
use crate::context::CoreContext;
use crate::host::HttpRequest;
use crate::net::normalize_base_url;
use crate::session::store::{self, KEY_DEVICE_ID_JF, KEY_SERVER_URL};
use crate::session::{Session, SessionMode, SessionUser, install};

/// L'étiquette de dérivation de la clé du pli (`QUICK_CONNECT_SEAL_INFO`).
const SEAL_INFO: &str = "tentacle-quick-connect-v1";
/// Clés d'un ANCIEN jumelage : sans cette purge, son jeton Jellyfin pouvait ressortir.
const STALE_KEYS: [&str; 2] = ["tentacle_jellyfin_token", "tentacle_jellyfin_url"];
/// La sonde d'une adresse du pli ne retient pas la connexion.
const PROBE_TIMEOUT_MS: u32 = 4_000;

/// Ce que rend un relevé.
pub(super) enum Claimed {
    /// En attente ; le serveur peut demander un autre rythme (secondes).
    Pending(Option<u32>),
    Denied,
    Expired,
    /// Validée, mais ce qui est rendu ne peut pas être accepté (pli absent ou illisible).
    Broken,
    Delivered(Delivered),
}

pub(super) struct Delivered {
    payload: Value,
    /// Le contenu vient d'un pli : ce qu'il dit du serveur est prouvé.
    sealed: bool,
}

#[derive(Serialize, Deserialize)]
struct Sealed {
    epk: String,
    nonce: String,
    ciphertext: String,
}

#[derive(Serialize, Deserialize)]
struct ClaimReply {
    status: String,
    interval: Option<u32>,
    delivered: Option<Value>,
    sealed: Option<Sealed>,
}

fn open_sealed(context: &CoreContext, attempt: &Attempt, sealed: &Sealed) -> Option<Value> {
    let own = attempt.key.as_ref()?;
    let sender: [u8; 32] = base64url_decode(&sealed.epk)?.try_into().ok()?;
    let nonce: [u8; 12] = base64url_decode(&sealed.nonce)?.try_into().ok()?;
    let ciphertext = base64url_decode(&sealed.ciphertext)?;
    let opened = context
        .host
        .sealing
        .as_ref()?
        .open(own, &sender, &nonce, &ciphertext, SEAL_INFO)?;
    serde_json::from_slice(&opened).ok()
}

/// `POST /api/quick-connect/claim { secret }` ; `None` : pas de réponse lisible (on redemandera).
pub(super) async fn claim(context: &CoreContext, server_url: &str, attempt: &Attempt) -> Option<Claimed> {
    let request = HttpRequest::post(format!("{server_url}/api/quick-connect/claim"))
        .json(&json!({ "secret": attempt.secret }))
        .timeout(context.net.request_timeout_ms());
    let response = context.host.http.send(request).await.ok()?;
    let reply: ClaimReply = response.json().filter(|_| response.is_success())?;
    Some(match reply.status.as_str() {
        "pending" => Claimed::Pending(reply.interval),
        "denied" => Claimed::Denied,
        "expired" => Claimed::Expired,
        "approved" => match (&attempt.key, reply.sealed, reply.delivered) {
            (Some(_), Some(sealed), _) => match open_sealed(context, attempt, &sealed) {
                Some(payload) => Claimed::Delivered(Delivered { payload, sealed: true }),
                None => Claimed::Broken,
            },
            // Une clé a été donnée : une session en clair n'est pas celle qu'on attend.
            (Some(_), None, _) => Claimed::Broken,
            (None, _, Some(payload)) => Claimed::Delivered(Delivered { payload, sealed: false }),
            (None, _, None) => Claimed::Broken,
        },
        _ => return None,
    })
}

/// `scheme://hôte[:port]`, en minuscules, sans le port par défaut — ce que le serveur met dans son pli.
pub(super) fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "http" => ":80",
        "https" => ":443",
        _ => return None,
    };
    let authority = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    Some(format!(
        "{scheme}://{}",
        authority.strip_suffix(default_port).unwrap_or(&authority)
    ))
}

/// Les adresses que le serveur se reconnaît dans son pli (`server.addresses`, `server.reachedAt`).
fn proven_addresses(payload: &Value) -> Vec<String> {
    let server = payload.get("server");
    let mut addresses: Vec<String> = server
        .and_then(|server| server.get("addresses"))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    if let Some(reached) = server
        .and_then(|server| server.get("reachedAt"))
        .and_then(Value::as_str)
    {
        addresses.push(reached.to_owned());
    }
    addresses
}

/// Ce serveur répond-il à cette adresse ? (`GET /api/config` → `serverId`.)
pub(super) async fn answers_as(context: &CoreContext, address: &str, server_id: &str) -> bool {
    let request = HttpRequest::get(format!("{}/api/config", normalize_base_url(address))).timeout(PROBE_TIMEOUT_MS);
    match context.host.http.send(request).await {
        Ok(response) if response.is_success() => response
            .json::<Value>()
            .is_some_and(|config| config.get("serverId").and_then(Value::as_str) == Some(server_id)),
        _ => false,
    }
}

/// L'adresse où employer la session : celle par laquelle on est passé si le pli la
/// reconnaît, sinon une adresse du pli où CE serveur répond — sinon rien.
async fn trusted_address(context: &CoreContext, used: &str, delivered: &Delivered) -> Option<String> {
    if !delivered.sealed {
        return Some(used.to_owned());
    }
    let proven = proven_addresses(&delivered.payload);
    let used_origin = origin_of(used)?;
    if proven
        .iter()
        .any(|address| origin_of(address).as_deref() == Some(used_origin.as_str()))
    {
        return Some(used.to_owned());
    }
    let server_id = delivered.payload.pointer("/server/serverId").and_then(Value::as_str)?;
    for address in &proven {
        if answers_as(context, address, server_id).await {
            return Some(normalize_base_url(address).to_owned());
        }
    }
    None
}

/// Ouvre la session remise ; `Failed` si elle ne peut être ni acceptée ni gardée.
pub(super) async fn adopt(context: &CoreContext, used: &str, delivered: Delivered) -> RapidState {
    let Some(server_url) = trusted_address(context, used, &delivered).await else {
        return RapidState::Failed;
    };
    let payload = &delivered.payload;
    let opened = match payload.get("session").and_then(Value::as_str) {
        Some("device") => open_device(context, &server_url, payload).await,
        Some("account") => open_account(context, &server_url, payload).await,
        _ => None,
    };
    if opened.is_some() {
        RapidState::Approved
    } else {
        RapidState::Failed
    }
}

/// La session d'APPAREIL d'une TV — celle d'un jumelage (`session/pairing.rs`), sous les mêmes clés.
async fn open_device(context: &CoreContext, server_url: &str, payload: &Value) -> Option<()> {
    let token = payload
        .get("token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())?;
    let user = payload.get("user")?;
    let user = SessionUser::from_json(json!({ "Id": user.get("id")?, "Name": user.get("name")? }))?;
    let keys = &context.services.store;
    for key in STALE_KEYS {
        let _ = keys.remove(key).await;
    }
    keys.set(KEY_SERVER_URL, server_url).await.ok()?;
    let (jellyfin, server) = store::server_access(context, server_url, Some(token.to_owned()))
        .await
        .ok()?;
    let session = Session {
        mode: SessionMode::Server,
        user,
        jellyfin,
        server: Some(server),
        server_id: None,
    };
    store::save(context, &session).await.ok()?;
    install(context, Some(session)).map(|_| ())
}

/// La session de COMPTE — celle d'une connexion par mot de passe (`session/server.rs`) : l'identité
/// d'appareil que le serveur a présentée à Jellyfin est ADOPTÉE avant d'ouvrir.
async fn open_account(context: &CoreContext, server_url: &str, payload: &Value) -> Option<()> {
    let access_token = payload
        .get("AccessToken")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())?;
    if let Some(device_id) = payload
        .get("DeviceId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    {
        context.services.store.set(KEY_DEVICE_ID_JF, device_id).await.ok()?;
    }
    let auth = crate::session::direct::AuthResult {
        user: payload.get("User").cloned().unwrap_or(Value::Null),
        access_token: access_token.to_owned(),
        server_id: payload.get("ServerId").and_then(Value::as_str).map(str::to_owned),
    };
    crate::session::server::open(context, server_url, auth)
        .await
        .ok()
        .map(|_| ())
}

//! LA CONNEXION RAPIDE, côté appareil DÉJÀ CONNECTÉ — Réglages › « Connexion
//! rapide », avec un serveur Tentacle qui déclare `account.quickConnect` :
//! trouver la demande que désigne un code tapé (ou le lien d'un QR code), la
//! valider ou la refuser, lister et révoquer les sessions ouvertes par code.
//!
//! Le serveur décide de tout (une session PERSONNELLE seulement, le compte doit
//! pouvoir se connecter…) ; ici on ne fait que demander et dire le refus par
//! son code (mots : espace i18n `quickConnect`, `refusals.<code>`).
//!
//! En DIRECT, la même entrée approuve un code Quick Connect de Jellyfin
//! (`accounts/approve_code.rs`) ; devant un serveur d'avant, c'est « Jumeler une
//! TV » et son code de quatre caractères (`accounts/pair_server.rs`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::codes::{RapidVia, parse_code, parse_link};
use super::invite;
use crate::accounts::access::account_connect_refusal_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::SessionMode;

const CAPABILITY: &str = "account.quickConnect";
/// Les refus du serveur, liste FERMÉE (`QUICK_CONNECT_REFUSALS`).
const REFUSALS: [&str; 13] = [
    "disabled",
    "invalid_request",
    "too_many_requests",
    "unknown_code",
    "expired",
    "already_approved",
    "personal_session_required",
    "demo_account",
    "account_sessions_unavailable",
    "key_mismatch",
    "no_address",
    "relay_unavailable",
    "jellyfin_unreachable",
];

/// Ce que la session en cours peut faire de la connexion rapide.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidEntry {
    /// Le serveur sait faire ET l'administration l'a laissée allumée.
    pub available: bool,
    /// Un téléphone, un ordinateur peuvent recevoir une session de compte par code.
    pub account: bool,
    /// Un appareil à distance peut passer par le relais.
    pub relay: bool,
    /// L'autre sens (`rapid/invite`) : montrer ici un code qu'un téléphone lit. Le serveur sait faire, et un
    /// téléphone peut recevoir une session de compte.
    #[serde(default)]
    pub invite: bool,
}

/// La demande qu'on s'apprête à valider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidRequest {
    pub request_id: String,
    /// `tv`, `mobile`, `desktop`, `web`.
    pub kind: String,
    pub device_name: String,
    /// `device` : une TV, regarder seulement ; `account` : la session complète du compte.
    pub grants: String,
    /// `local` : sur le même réseau que le serveur ; `remote` : ailleurs. Constaté, jamais déclaré.
    pub origin: String,
    pub via: RapidVia,
    /// La clé lue sur l'écran (QR code) est bien celle de la demande.
    pub key_verified: bool,
    /// Le compte qui valide est administrateur : la session le sera aussi.
    pub administrator: bool,
}

/// L'issue d'une recherche. ⚠️ L'étiquette est `outcome`, jamais `kind` : la demande trouvée porte
/// déjà un champ `kind` (la sorte d'appareil), que l'étiquette écraserait.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidLookup {
    Found(RapidRequest),
    /// Ni six chiffres, ni huit signes dont la clé de contrôle tient : rien n'a été demandé.
    BadCode,
    /// Le refus du serveur, par son code.
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidApproval {
    /// Validée (ou refusée, pour `deny`) : l'appareil l'apprend à son prochain relevé.
    Done { device_name: Option<String> },
    /// Le refus du serveur, par son code.
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
    /// Le serveur refuse ce COMPTE (désactivé, hors plage, trop de sessions) :
    /// son code (`accountAccess:refusals.<code>`) et le maximum fixé, s'il y en a un.
    AccountRefused { code: String, max_sessions: Option<f64> },
}

/// Une session de compte ouverte par code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidSession {
    pub id: String,
    pub device_name: String,
    pub kind: String,
    pub origin: String,
    pub username: String,
    /// La date ISO de la connexion.
    pub created_at: String,
}

/// Le code de refus d'un corps `{ "error": "…" }` ; inconnu : `server_error`.
pub(super) fn refusal_of(status: u16, body: &[u8]) -> &'static str {
    let error = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(str::to_owned));
    match error.and_then(|error| REFUSALS.into_iter().find(|known| *known == error)) {
        Some(known) => known,
        None if status == 429 => "too_many_requests",
        None if status == 404 => "unknown_code",
        None => "server_error",
    }
}

/// Le temps laissé au serveur pour DIRE ce qu'il sait faire, juste après l'ouverture d'une session.
const CAPABILITIES_WAIT_MS: u64 = 5_000;
const CAPABILITIES_STEP_MS: u64 = 50;

/// Une session de serveur qui déclare la capacité ? Juste après l'ouverture d'une session (une
/// connexion rapide qui vient d'aboutir, mesuré au banc le 24/11), la configuration du serveur n'a
/// pas encore répondu : on attend que le fait soit établi — borné —, sinon l'écran croirait la
/// fonction absente et montrerait « Jumeler une TV » devant un serveur qui sait faire.
pub(super) async fn server_declares(context: &CoreContext) -> bool {
    declares(context, CAPABILITY).await
}

/// La même attente, pour la capacité `capability`.
pub(super) async fn declares(context: &CoreContext, capability: &str) -> bool {
    let on_server = |context: &CoreContext| {
        context
            .session
            .current()
            .is_some_and(|session| session.mode == SessionMode::Server)
    };
    if !on_server(context) {
        return false;
    }
    let mut waited = 0;
    while !context.capabilities.settled() && waited < CAPABILITIES_WAIT_MS {
        context.timers.wait(CAPABILITIES_STEP_MS).await;
        waited += CAPABILITIES_STEP_MS;
    }
    on_server(context) && context.capabilities.server_has(capability)
}

/// `rapid/entry` : rien tant que la session n'est pas celle d'un serveur qui déclare la capacité.
pub async fn entry(context: &CoreContext) -> Result<RapidEntry, Refusal> {
    if !server_declares(context).await {
        return Ok(RapidEntry::default());
    }
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let config: Value = server.get("/api/config").await.map_err(|error| Refusal(error.code()))?;
    let flag = |name: &str| {
        config
            .pointer(&format!("/features/quickConnect/{name}"))
            .and_then(Value::as_bool)
            == Some(true)
    };
    let available = flag("enabled");
    Ok(RapidEntry {
        available,
        account: available && flag("account"),
        relay: available && flag("relay"),
        invite: available && flag("account") && context.capabilities.server_has(invite::CAPABILITY),
    })
}

/// `rapid/lookup` : un code tapé, ou le lien d'un QR code (qui porte aussi la clé de l'appareil).
pub async fn lookup(context: &CoreContext, input: &str) -> Result<RapidLookup, Refusal> {
    let link = parse_link(input.trim());
    let typed = link.as_ref().map_or(input, |link| link.code.as_str());
    let Some((_, code)) = parse_code(typed) else {
        return Ok(RapidLookup::BadCode);
    };
    let mut body = json!({ "code": code });
    if let Some(key) = link.and_then(|link| link.key) {
        body["key"] = json!(key);
    }
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let request = server
        .request(HttpMethod::Post, "/api/quick-connect/lookup", &[])
        .json(&body);
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Ok(RapidLookup::Refused {
            code: refusal_of(response.status, &response.body),
        });
    }
    response
        .json::<RapidRequest>()
        .map(RapidLookup::Found)
        .ok_or(Refusal("server_unreadable"))
}

/// Les refus après lesquels la demande n'existe plus : il n'y a plus rien à confirmer.
const GONE: [&str; 3] = ["unknown_code", "expired", "already_approved"];

/// `rapid/approve` et `rapid/deny`. Une demande née d'une invitation (`invite.rs`) finit l'invitation avec elle ;
/// une réponse qui n'est pas partie la laisse à l'écran.
pub async fn decide(context: &CoreContext, gesture: &str, request_id: &str) -> Result<RapidApproval, Refusal> {
    let paused = invite::pause(context, request_id);
    let outcome = send(context, gesture, request_id).await;
    let over = match &outcome {
        Ok(RapidApproval::Done { .. }) => true,
        Ok(RapidApproval::Refused { code }) => GONE.contains(code),
        Ok(RapidApproval::AccountRefused { .. }) | Err(_) => false,
    };
    if let Some(paused) = paused.filter(|_| !over) {
        invite::resume(context, paused);
    }
    outcome
}

async fn send(context: &CoreContext, gesture: &str, request_id: &str) -> Result<RapidApproval, Refusal> {
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let path = format!("/api/quick-connect/{gesture}");
    let request = server
        .request(HttpMethod::Post, &path, &[])
        .json(&json!({ "requestId": request_id }));
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    let body: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
    if response.is_success() {
        return Ok(RapidApproval::Done {
            device_name: body.get("deviceName").and_then(Value::as_str).map(str::to_owned),
        });
    }
    if let Some(refusal) = account_connect_refusal_of(&body) {
        return Ok(RapidApproval::AccountRefused {
            code: refusal.code.to_owned(),
            max_sessions: refusal.max_sessions,
        });
    }
    Ok(RapidApproval::Refused {
        code: refusal_of(response.status, &response.body),
    })
}

/// `rapid/sessions`.
pub async fn sessions(context: &CoreContext, all: bool) -> Result<Vec<RapidSession>, Refusal> {
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let query: &[(&str, &str)] = if all { &[("all", "1")] } else { &[] };
    server
        .get_with("/api/quick-connect/sessions", query)
        .await
        .map_err(|error| Refusal(error.code()))
}

/// `rapid/revoke` : la session est révoquée, la liste relue.
pub async fn revoke(context: &CoreContext, id: &str) -> Result<Vec<RapidSession>, Refusal> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(Refusal("invalid_request"));
    }
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let path = format!("/api/quick-connect/sessions/{id}");
    server
        .write(HttpMethod::Delete, &path, None::<&Value>)
        .await
        .map_err(|error| Refusal(error.code()))?;
    sessions(context, false).await
}

//! « JUMELER VOTRE TV », la part de l'ADMINISTRATEUR (`PairedDevicesSection.tsx`,
//! `ProvisioningCodeSection.tsx` du bureau d'avant) : TOUS les appareils jumelés du serveur
//! (`GET /api/pair/devices`, révocables par `DELETE /api/pair/devices/:id`) et le code de
//! PROVISIONNEMENT (`/api/admin/provisioning`) — un code long et réutilisable, désactivé par défaut,
//! qui jumelle une TV sans configuration au nom d'un compte Jellyfin DÉDIÉ ; l'activer exige une
//! date d'expiration future, un compte dédié et l'URL publique du serveur. Le serveur ne rend
//! jamais de jeton, et le mot de passe du compte dédié ne fait que traverser.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::iso_date::js_date_parse;
use crate::host::HttpMethod;

/// Un appareil jumelé, vu par l'administrateur (`toView` du serveur, sans jeton).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminPairedDevice {
    pub id: String,
    pub name: String,
    /// Le compte Jellyfin de l'appareil.
    pub username: String,
    pub last_seen_ms: Option<i64>,
    pub created_ms: Option<i64>,
}

/// L'état du code de provisionnement (`toState`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProvisioningState {
    pub code: String,
    pub enabled: bool,
    /// ISO 8601 ; `None` : aucune date.
    pub expires_at: Option<String>,
    /// Le compte dédié (vide : aucun).
    pub account: String,
    /// Vide : l'URL publique du serveur n'est pas réglée — la section est en lecture seule.
    pub public_url: String,
}

/// Ce qu'a rendu un geste sur le code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ProvisioningOutcome {
    State {
        state: ProvisioningState,
    },
    /// Refusé par le serveur : sa phrase (« Une date d'expiration est requise… »), s'il en dit une.
    Refused {
        message: Option<String>,
    },
}

/// La liste du serveur, lue (pur) : une ligne sans identifiant est ignorée.
pub fn admin_devices_of(list: &Value) -> Vec<AdminPairedDevice> {
    let text = |device: &Value, key: &str| device.get(key).and_then(Value::as_str).map(str::to_owned);
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|device| {
            Some(AdminPairedDevice {
                id: text(device, "id").filter(|id| !id.is_empty())?,
                name: text(device, "name").unwrap_or_default(),
                username: text(device, "username").unwrap_or_default(),
                last_seen_ms: text(device, "lastSeen").as_deref().and_then(js_date_parse),
                created_ms: text(device, "createdAt").as_deref().and_then(js_date_parse),
            })
        })
        .collect()
}

/// L'état du code, lu (pur) ; `None` : la réponse n'en a pas la forme.
pub fn provisioning_of(answer: &Value) -> Option<ProvisioningState> {
    let text = |key: &str| answer.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(ProvisioningState {
        code: text("code")?,
        enabled: answer.get("enabled").and_then(Value::as_bool).unwrap_or(false),
        expires_at: text("expiresAt").filter(|at| !at.is_empty()),
        account: text("account").unwrap_or_default(),
        public_url: text("publicUrl").unwrap_or_default(),
    })
}

/// Le corps de `PUT` : la date seulement à l'activation, le compte dédié seulement si identifiant ET
/// mot de passe sont donnés (`ProvisioningCodeSection` › `apply`).
pub fn provisioning_body(
    enabled: bool,
    expires_at: Option<&str>,
    username: Option<&str>,
    password: Option<&str>,
) -> Value {
    let mut body = Map::new();
    body.insert("enabled".to_owned(), json!(enabled));
    if let Some(at) = expires_at.filter(|_| enabled).filter(|at| !at.is_empty()) {
        body.insert("expiresAt".to_owned(), json!(at));
    }
    if let (Some(user), Some(secret)) = (
        username.filter(|user| !user.is_empty()),
        password.filter(|secret| !secret.is_empty()),
    ) {
        body.insert("username".to_owned(), json!(user));
        body.insert("password".to_owned(), json!(secret));
    }
    Value::Object(body)
}

/// Tous les appareils jumelés.
pub async fn all_devices(context: &CoreContext) -> Result<Vec<AdminPairedDevice>, Refusal> {
    Ok(admin_devices_of(
        &context.tentacle()?.get::<Value>("/api/pair/devices").await?,
    ))
}

/// Révoquer un appareil (déjà révoqué ailleurs, 404 : c'est fait aussi), puis la liste relue.
pub async fn revoke_any_device(context: &CoreContext, id: &str) -> Result<Vec<AdminPairedDevice>, Refusal> {
    let server = context.tentacle()?;
    let path = format!("/api/pair/devices/{}", super::account_actions::urlencoding_path(id));
    match server.write(HttpMethod::Delete, &path, None::<&Value>).await {
        Ok(_) | Err(crate::session::TentacleError::NotFound) => {}
        Err(error) => return Err(error.into()),
    }
    all_devices(context).await
}

/// Un geste sur le code : la réponse du serveur, ou sa phrase de refus.
async fn provisioning_call(
    context: &CoreContext,
    method: HttpMethod,
    path: &str,
    body: Option<Value>,
) -> Result<ProvisioningOutcome, Refusal> {
    let server = context.tentacle()?;
    let mut request = server.request(method, path, &[]);
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = context.host.http.send(request).await.map_err(|_| Refusal("network"))?;
    let answer: Value = response.json().unwrap_or(Value::Null);
    if response.is_success() {
        return provisioning_of(&answer)
            .map(|state| ProvisioningOutcome::State { state })
            .ok_or(Refusal("bad_answer"));
    }
    if matches!(response.status, 401 | 403) && answer.get("message").is_none() {
        return Err(Refusal("forbidden"));
    }
    Ok(ProvisioningOutcome::Refused {
        message: answer.get("message").and_then(Value::as_str).map(str::to_owned),
    })
}

pub async fn provisioning(context: &CoreContext) -> Result<ProvisioningOutcome, Refusal> {
    provisioning_call(context, HttpMethod::Get, "/api/admin/provisioning", None).await
}

pub async fn set_provisioning(context: &CoreContext, body: Value) -> Result<ProvisioningOutcome, Refusal> {
    provisioning_call(context, HttpMethod::Put, "/api/admin/provisioning", Some(body)).await
}

pub async fn regenerate_provisioning(context: &CoreContext) -> Result<ProvisioningOutcome, Refusal> {
    provisioning_call(context, HttpMethod::Post, "/api/admin/provisioning/regenerate", None).await
}

#[cfg(test)]
#[path = "pair_admin_tests.rs"]
mod tests;

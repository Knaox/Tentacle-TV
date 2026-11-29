//! Le REST de l'affinité (`/api/watch-together/affinity*`, contrat GELÉ) — les mêmes
//! appels que `affinityApi.ts`. Un refus porte le code métier du serveur (`{ code }`),
//! lu d'une liste fermée : `answered`, `need_two_members`, `empty_catalog`, et les
//! codes d'une séance périmée.

use serde::Serialize;
use serde_json::{Value, json};

use super::model::{AffinityKind, AffinityKinds, AffinityState, AffinityVerdict};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::TentacleError;

const BASE: &str = "/api/watch-together/affinity";

/// Les codes métier connus, et leur refus à la porte.
const CODES: &[(&str, &str)] = &[
    ("answered", "wt_affinity_answered"),
    ("need_two_members", "wt_affinity_need_two"),
    ("empty_catalog", "wt_affinity_empty_catalog"),
    ("stale_session", "wt_affinity_stale_session"),
    ("no_session", "wt_affinity_no_session"),
    ("not_participant", "wt_affinity_not_participant"),
    ("not_in_group", "wt_affinity_not_in_group"),
];

/// Un 404 SANS code : un serveur d'avant l'affinité.
pub const REFUSAL_TOO_OLD: &str = "wt_affinity_server_too_old";

/// La séance tenue par le client n'est plus celle du serveur (`isAffinityGone`).
pub fn is_gone(refusal: Refusal) -> bool {
    matches!(
        refusal.0,
        "wt_affinity_stale_session"
            | "wt_affinity_no_session"
            | "wt_affinity_not_participant"
            | "wt_affinity_not_in_group"
    )
}

fn refusal_of(status: u16, body: &[u8]) -> Refusal {
    let code = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("code").and_then(Value::as_str).map(str::to_owned));
    match code {
        Some(code) => CODES.iter().find(|(known, _)| *known == code).map_or_else(
            || TentacleError::from_status(status).into(),
            |(_, refusal)| Refusal(refusal),
        ),
        None if status == 404 => Refusal(REFUSAL_TOO_OLD),
        None => TentacleError::from_status(status).into(),
    }
}

async fn call(
    context: &CoreContext,
    method: HttpMethod,
    tail: &str,
    query: &[(&str, &str)],
    body: Option<&impl Serialize>,
) -> Result<Value, Refusal> {
    let server = context.tentacle()?;
    let path = format!("{BASE}{tail}");
    let mut request = server.request(method, &path, query);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(refusal_of(response.status, &response.body));
    }
    Ok(serde_json::from_slice(&response.body).unwrap_or(Value::Null))
}

fn state_of(body: &Value) -> Option<AffinityState> {
    serde_json::from_value(body.get("state").cloned().unwrap_or(Value::Null)).ok()
}

fn cards_of(body: &Value) -> Vec<Value> {
    body.get("cards").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// La séance de ma salle, ou rien. Un serveur d'avant l'affinité répond 404 : pas de séance.
pub async fn current(context: &CoreContext) -> Result<Option<AffinityState>, Refusal> {
    match call(context, HttpMethod::Get, "", &[], None::<&Value>).await {
        Ok(body) => Ok(state_of(&body)),
        Err(Refusal(REFUSAL_TOO_OLD)) => Ok(None),
        Err(refusal) => Err(refusal),
    }
}

pub async fn kinds(context: &CoreContext) -> Result<AffinityKinds, Refusal> {
    let body = call(context, HttpMethod::Get, "/kinds", &[], None::<&Value>).await?;
    let counts = &body["counts"];
    let mut kinds = AffinityKinds {
        resume: serde_json::from_value(body["resume"].clone()).unwrap_or_default(),
        ..AffinityKinds::default()
    };
    for kind in AffinityKind::ALL {
        kinds.set_count(kind, counts[kind.wire()].as_f64().unwrap_or(0.0));
    }
    Ok(kinds)
}

/// Lance la séance (chez tout le groupe), la reprend, ou change de type.
pub async fn start(context: &CoreContext, kind: AffinityKind) -> Result<Option<AffinityState>, Refusal> {
    let body = call(
        context,
        HttpMethod::Post,
        "",
        &[],
        Some(&json!({ "kind": kind.wire() })),
    )
    .await?;
    Ok(state_of(&body))
}

/// Rejoint la séance : son numéro et les premières cartes.
pub async fn join(context: &CoreContext, limit: u32) -> Result<(f64, Vec<Value>), Refusal> {
    let body = call(
        context,
        HttpMethod::Post,
        "/join",
        &[],
        Some(&json!({ "limit": limit })),
    )
    .await?;
    Ok((body["sessionId"].as_f64().unwrap_or(0.0), cards_of(&body)))
}

pub async fn leave(context: &CoreContext) -> Result<(), Refusal> {
    call(context, HttpMethod::Post, "/leave", &[], Some(&json!({})))
        .await
        .map(|_| ())
}

pub async fn cards(
    context: &CoreContext,
    session_id: f64,
    limit: u32,
    exclude: &[String],
) -> Result<Vec<Value>, Refusal> {
    let session = (session_id as i64).to_string();
    let limit = limit.to_string();
    let exclude = exclude.join(",");
    let query = [
        ("sessionId", session.as_str()),
        ("limit", limit.as_str()),
        ("exclude", exclude.as_str()),
    ];
    let body = call(context, HttpMethod::Get, "/cards", &query, None::<&Value>).await?;
    Ok(cards_of(&body))
}

/// Un verdict ; rend s'il vient de faire un match, et l'état qui le porte.
pub async fn vote(
    context: &CoreContext,
    session_id: f64,
    key: &str,
    verdict: AffinityVerdict,
) -> Result<(bool, Option<AffinityState>), Refusal> {
    let body = json!({ "sessionId": session_id as i64, "key": key, "verdict": verdict.wire() });
    let reply = call(context, HttpMethod::Post, "/votes", &[], Some(&body)).await?;
    Ok((reply["matched"].as_bool().unwrap_or(false), state_of(&reply)))
}

pub async fn undo(context: &CoreContext, session_id: f64, key: &str) -> Result<(), Refusal> {
    let tail = format!("/votes/{}", crate::text::encode_uri_component(key));
    let session = (session_id as i64).to_string();
    call(
        context,
        HttpMethod::Delete,
        &tail,
        &[("sessionId", session.as_str())],
        None::<&Value>,
    )
    .await
    .map(|_| ())
}

/// « Continuer à swiper » : le match est écarté chez tous. Rend l'état.
pub async fn dismiss(context: &CoreContext, key: &str) -> Result<Option<AffinityState>, Refusal> {
    let body = call(context, HttpMethod::Post, "/dismiss", &[], Some(&json!({ "key": key }))).await?;
    Ok(state_of(&body))
}

/// « Regarder ensemble » : refusé (`answered`) si quelqu'un a répondu avant.
pub async fn launch(context: &CoreContext, key: &str) -> Result<(), Refusal> {
    call(context, HttpMethod::Post, "/launch", &[], Some(&json!({ "key": key })))
        .await
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_le_code_metier_sinon_le_statut() {
        assert_eq!(
            refusal_of(409, br#"{"code":"answered"}"#),
            Refusal("wt_affinity_answered")
        );
        assert_eq!(refusal_of(404, b"{}"), Refusal(REFUSAL_TOO_OLD));
        assert_eq!(refusal_of(409, br#"{"code":"inconnu"}"#), Refusal("server_error"));
        assert!(is_gone(refusal_of(409, br#"{"code":"stale_session"}"#)));
        assert!(!is_gone(refusal_of(409, br#"{"code":"answered"}"#)));
    }
}

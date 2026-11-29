//! Les GESTES et les VUES de l'extension de musique —
//! `pluginMusic/musicRequests.ts` : le cœur et l'ajout en playlist (réponse
//! immédiate, la résolution arrive par `music:resolved`), la liste d'attente
//! du compte, les vues hors bibliothèque, la radio d'un titre.

use serde_json::{Map, Value, json};

use super::manifest::MusicProvider;
use super::requests::call;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::mode::paths::encode_uri_component;
use crate::session::TentacleError;

fn refusal(reason: &str, message: Value) -> Value {
    json!({ "ok": false, "reason": reason, "message": message })
}

/// Le résultat d'un geste, dans la forme du contrat (`ExternalActionOutcome`).
pub fn read_outcome(raw: &Value) -> Value {
    let state = raw["state"]
        .as_str()
        .filter(|state| matches!(*state, "pending" | "library"));
    if let (Some(true), Some(state)) = (raw["ok"].as_bool(), state) {
        return json!({ "ok": true, "state": state, "operationId": raw["operationId"], "jellyfinId": raw["jellyfinId"] });
    }
    if raw["ok"] == false {
        let reason = raw.get("reason").filter(|reason| !reason.is_null()).cloned();
        return json!({ "ok": false, "reason": reason.unwrap_or(json!("failed")), "message": raw["message"] });
    }
    refusal("failed", Value::Null)
}

/// Un refus HTTP de l'extension, dans la liste fermée du contrat.
pub fn refusal_of(error: TentacleError) -> Value {
    let reason = match error.status() {
        Some(403) => "forbidden",
        Some(404) => "notFound",
        Some(429) => "quota",
        None => "unavailable",
        Some(status) if status >= 500 => "unavailable",
        Some(_) => "failed",
    };
    refusal(reason, Value::Null)
}

/// Un geste (`like`, `playlistAdd`) : la réponse de l'extension, ou son refus.
pub async fn action(context: &CoreContext, provider: &MusicProvider, route: &str, body: Value) -> Value {
    let Some(path) = provider.route(route) else {
        return refusal("unavailable", Value::Null);
    };
    match call(context, HttpMethod::Post, &path, &[], Some(&body)).await {
        Ok(raw) => read_outcome(&raw),
        Err(error) => refusal_of(error),
    }
}

/// Les entrées en attente du compte ; aucune si l'extension n'en tient pas.
pub async fn pending(context: &CoreContext, provider: &MusicProvider) -> Result<Value, TentacleError> {
    let Some(path) = provider.route("pending") else {
        return Ok(json!({ "items": [] }));
    };
    let raw = call(context, HttpMethod::Get, &path, &[], None).await?;
    let items: Vec<Value> = raw["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter(|item| item["operationId"].is_string())
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({ "items": items }))
}

/// Retire une entrée en attente ; faux : refusée ou introuvable (un refus HTTP seulement).
pub async fn remove_pending(context: &CoreContext, provider: &MusicProvider, operation_id: &str) -> bool {
    let Some(base) = provider.route("pending") else {
        return false;
    };
    let path = format!("{base}/{}", encode_uri_component(operation_id));
    match call(context, HttpMethod::Delete, &path, &[], None).await {
        Ok(_) => true,
        Err(error) => error.status().is_none(),
    }
}

/// Une vue hors bibliothèque (`album`, `artist`, `playlist`) ; `null` si l'extension n'en sert pas.
pub async fn view(
    context: &CoreContext,
    provider: &MusicProvider,
    route: &str,
    id: &str,
) -> Result<Value, TentacleError> {
    let Some(base) = provider.route(route) else {
        return Ok(Value::Null);
    };
    call(
        context,
        HttpMethod::Get,
        &format!("{base}/{}", encode_uri_component(id)),
        &[],
        None,
    )
    .await
}

/// Un jeton de page suivante lisible : opaque, court, sans caractère qui changerait l'adresse.
fn radio_cursor(cursor: &str) -> bool {
    (1..=2048).contains(&cursor.len())
        && cursor
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'%' | b'='))
}

/// Ce qu'une page de radio rend : ses titres lisibles et le jeton de la suivante ; `null` si elle est illisible.
pub fn read_radio_page(raw: &Value) -> Value {
    let Some(tracks) = raw["tracks"].as_array() else {
        return Value::Null;
    };
    let tracks: Vec<Value> = tracks
        .iter()
        .filter(|track| track["key"].is_string())
        .cloned()
        .collect();
    let cursor = raw["cursor"].as_str().filter(|cursor| radio_cursor(cursor));
    json!({ "tracks": tracks, "cursor": cursor })
}

/// Une page de la radio d'un titre ; `null` si l'extension n'en sert pas, ou en cas d'échec.
pub async fn radio_page(
    context: &CoreContext,
    provider: &MusicProvider,
    external_id: &str,
    cursor: Option<&str>,
) -> Value {
    let Some(base) = provider.route("radio") else {
        return Value::Null;
    };
    if cursor.is_some_and(|cursor| !radio_cursor(cursor)) {
        return Value::Null;
    }
    let path = format!("{base}/{}", encode_uri_component(external_id));
    let query: Vec<(&str, &str)> = cursor.map(|cursor| ("cursor", cursor)).into_iter().collect();
    match call(context, HttpMethod::Get, &path, &query, None).await {
        Ok(raw) => read_radio_page(&raw),
        Err(_) => Value::Null,
    }
}

/// Le corps d'un ajout en playlist ; `duplicate` ne part que confirmé.
pub fn playlist_add_body(external_id: &str, playlist_id: &str, position: &Value, duplicate: bool) -> Value {
    let mut body = Map::new();
    body.insert("externalId".to_owned(), json!(external_id));
    body.insert("playlistId".to_owned(), json!(playlist_id));
    body.insert("position".to_owned(), position.clone());
    if duplicate {
        body.insert("duplicate".to_owned(), json!(true));
    }
    Value::Object(body)
}

//! Ce que le LECTEUR demande à l'extension de musique —
//! `pluginMusic/musicRequests.ts` : la source de lecture (`resolve`),
//! l'anticipation (`prefetch`, jamais bloquante, jamais une erreur) et
//! l'écoute menée au bout (`played`). Les gestes et les vues : `gestures.rs`.

use serde_json::{Value, json};

use super::manifest::MusicProvider;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::player::sources::Resolved;
use crate::octave::state::OctaveState;
use crate::session::TentacleError;

/// Les raisons de refus que ce client sait dire ; une autre vaut « noStream ».
const REFUSAL_REASONS: [&str; 7] = [
    "unavailable",
    "region",
    "premium",
    "members",
    "age",
    "noStream",
    "preview",
];
/// Au plus par signal d'anticipation.
const PREFETCH_MAX: usize = 50;
/// Au-delà, la mémoire des signaux repart de zéro.
const PREFETCH_MEMORY: usize = 2_000;

pub(in crate::octave) async fn call(
    context: &CoreContext,
    method: HttpMethod,
    path: &str,
    query: &[(&str, &str)],
    body: Option<&Value>,
) -> Result<Value, TentacleError> {
    let client = context.tentacle()?;
    let mut request = client.request(method, path, query);
    // L'appareil s'annonce capable de requêtes déléguées : le relais en fait une poignée pour l'extension.
    #[cfg(not(target_arch = "wasm32"))]
    if crate::octave::client_fetch::agent::announcing(context) {
        request = request.header(crate::octave::client_fetch::agent::CLIENT_FETCH_ANNOUNCE_HEADER, "1");
    }
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = client.send(request, path).await?;
    // Une réponse sans JSON (un 204) n'est pas lisible : à chaque appel de dire ce qu'il en fait.
    response.json::<Value>().ok_or(TentacleError::Unreadable)
}

/// La source d'un identifiant dans la réponse de `resolve` : la DERNIÈRE entrée valide à son nom.
fn source_in(raw: &Value, id: &str) -> Option<Value> {
    raw.get("sources")?
        .as_array()?
        .iter()
        .rfind(|entry| entry["externalId"].as_str() == Some(id) && entry["source"]["url"].is_string())
        .map(|entry| entry["source"].clone())
}

/// Ce que `resolve` dit d'UN titre : sa source ; REFUSÉ par la source, sa
/// raison ; sans source parce que le budget de l'extension est atteint, le
/// délai à attendre ; sinon rien.
pub fn source_outcome(raw: &Value, id: &str) -> Resolved {
    if let Some(source) = source_in(raw, id) {
        return Resolved::Source(source);
    }
    let refused = raw.get("refused").and_then(Value::as_array).and_then(|list| {
        list.iter()
            .find(|entry| entry.get("externalId").and_then(Value::as_str) == Some(id))
    });
    if let Some(entry) = refused {
        let reason = entry["reason"]
            .as_str()
            .filter(|reason| REFUSAL_REASONS.contains(reason));
        return Resolved::Refused(reason.unwrap_or("noStream").to_owned());
    }
    let retry = &raw["retry"];
    match retry["afterMs"].as_f64() {
        Some(after_ms) if retry["reason"] == "budget" && after_ms >= 0.0 => Resolved::Retry(after_ms),
        _ => Resolved::None,
    }
}

/// La source d'un titre hors bibliothèque. `intent` : « next » (le lecteur
/// précharge le suivant), « retry » (« Réessayer ») ; « play » ne se dit pas.
pub async fn resolve_source(context: &CoreContext, provider: &MusicProvider, id: &str, intent: &str) -> Resolved {
    let Some(path) = provider.route("resolve") else {
        return Resolved::None;
    };
    let mut body = json!({ "ids": [id] });
    if intent != "play" {
        body["intent"] = json!(intent);
    }
    match call(context, HttpMethod::Post, &path, &[], Some(&body)).await {
        Ok(raw) => source_outcome(&raw, id),
        Err(_) => Resolved::None,
    }
}

/// Le silence après un signal d'anticipation, par intention : un survol se
/// redit au bout de 5 s ; `press` et `albums` passent toujours.
fn prefetch_silence_ms(intent: &str) -> f64 {
    match intent {
        "hover" => 5_000.0,
        "press" | "albums" => 0.0,
        _ => 30_000.0,
    }
}

/// Les titres à signaler : au plus une fois par (titre, intention) dans le silence de son
/// intention, et 50 par signal — ceux qui dépassent sont tenus pour dits.
pub fn fresh_prefetch(
    memory: &mut std::collections::HashMap<String, f64>,
    plugin_id: &str,
    ids: &[String],
    intent: &str,
    now_ms: f64,
) -> Vec<String> {
    let silence = prefetch_silence_ms(intent);
    let mut fresh: Vec<String> = ids
        .iter()
        .filter(|id| {
            let key = format!("{plugin_id}:{intent}:{id}");
            if memory.get(&key).is_some_and(|last| now_ms - last < silence) {
                return false;
            }
            memory.insert(key, now_ms);
            true
        })
        .cloned()
        .collect();
    if memory.len() > PREFETCH_MEMORY {
        memory.clear();
    }
    fresh.truncate(PREFETCH_MAX);
    fresh
}

/// L'anticipation : silencieuse, un échec ne remonte jamais.
pub async fn prefetch(context: &CoreContext, provider: &MusicProvider, ids: &[String], intent: &str) {
    let Some(path) = provider.route("prefetch").filter(|_| !ids.is_empty()) else {
        return;
    };
    let now_ms = context.now_ms() as f64;
    let fresh = context.with_state(|octave: &mut OctaveState| {
        fresh_prefetch(
            &mut octave.extension.recent_prefetch,
            &provider.plugin_id,
            ids,
            intent,
            now_ms,
        )
    });
    if fresh.is_empty() {
        return;
    }
    let body = json!({ "ids": fresh, "intent": intent });
    let _ = call(context, HttpMethod::Post, &path, &[], Some(&body)).await;
}

/// L'écoute menée au bout d'un titre hors bibliothèque : silencieuse, jamais bloquante.
pub async fn report_played(context: &CoreContext, provider: &MusicProvider, external_id: &str, completed: bool) {
    if let Some(path) = provider.route("played") {
        let body = json!({ "externalId": external_id, "completed": completed });
        let _ = call(context, HttpMethod::Post, &path, &[], Some(&body)).await;
    }
}

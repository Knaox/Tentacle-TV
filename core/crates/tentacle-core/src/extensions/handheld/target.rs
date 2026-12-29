//! LA CIBLE d'une notification, lue sans rien croire (`parseNotificationTarget`, `notificationTarget.ts`) : une push traverse
//! Apple ou Google, sa charge peut être n'importe quoi. Tout ce qui n'est pas exactement du contrat vaut « aucune cible » : la
//! notification garde alors la route de son type.

use serde_json::{Map, Value, json};

const MAX_PARAMS: usize = 12;
const MAX_PARAM_LENGTH: usize = 200;
/// Au-delà, une cible écrite en texte est refusée, pas tronquée.
const MAX_JSON: usize = 2_000;

fn is_plugin_id(id: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let mut bytes = id.bytes();
    id.len() <= 64
        && bytes.next().is_some_and(plain)
        && bytes.all(|byte| plain(byte) || matches!(byte, b'.' | b'_' | b'-'))
}

fn params_of(raw: Option<&Value>) -> Option<Option<Map<String, Value>>> {
    let Some(raw) = raw else { return Some(None) };
    let raw = raw.as_object().filter(|params| params.len() <= MAX_PARAMS)?;
    let mut out = Map::new();
    for (key, value) in raw {
        let named = (1..=32).contains(&key.len())
            && key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
        let text = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => return None,
        };
        if !named || text.encode_utf16().count() > MAX_PARAM_LENGTH {
            return None;
        }
        out.insert(key.clone(), Value::String(text));
    }
    Some(Some(out))
}

fn leaf(raw: &Value) -> Option<Value> {
    let text = |name: &str| raw.get(name).and_then(Value::as_str);
    match text("kind")? {
        "item" => {
            let id = text("itemId")?;
            let plain =
                (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
            plain.then(|| json!({ "kind": "item", "itemId": id }))
        }
        "extension" => {
            let (id, path) = (text("pluginId")?, text("path")?);
            let safe = path.starts_with('/')
                && path.encode_utf16().count() <= 200
                && !path.contains(|c: char| matches!(c, '?' | '#') || c.is_whitespace());
            if !is_plugin_id(id) || !safe {
                return None;
            }
            let mut out = json!({ "kind": "extension", "pluginId": id, "path": path });
            if let Some(params) = params_of(raw.get("params"))? {
                out["params"] = Value::Object(params);
            }
            Some(out)
        }
        _ => None,
    }
}

/// La cible, objet ou texte ; `Value::Null` : aucune.
pub fn parse_target(raw: &Value) -> Value {
    let read = raw.as_str().map(|text| {
        (text.len() <= MAX_JSON)
            .then(|| serde_json::from_str(text).ok())
            .flatten()
    });
    let raw = match &read {
        Some(Some(value)) => value,
        Some(None) => return Value::Null,
        None => raw,
    };
    title(raw).or_else(|| leaf(raw)).unwrap_or(Value::Null)
}

fn title(raw: &Value) -> Option<Value> {
    if raw.get("kind").and_then(Value::as_str) != Some("title") {
        return None;
    }
    let media = raw
        .get("mediaType")
        .and_then(Value::as_str)
        .filter(|media| matches!(*media, "movie" | "tv"))?;
    let id = raw
        .get("tmdbId")
        .and_then(Value::as_i64)
        .filter(|id| (1..=9_007_199_254_740_991).contains(id))?;
    let mut out = json!({ "kind": "title", "mediaType": media, "tmdbId": id });
    if let Some(fallback) = raw.get("fallback") {
        out["fallback"] = leaf(fallback)?;
    }
    Some(out)
}

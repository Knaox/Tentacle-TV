//! Les MOTS de la trace du lecteur — ceux du banc TypeScript
//! (`octavePlayerTraceKit.parity.test.ts`) : un ordre au moteur en une ligne,
//! une valeur en texte, une source abrégée rendue entière.

use serde_json::{Value, json};

use crate::octave::js;
use crate::octave::parity_kit::{canonical_value, fnv1a};

pub(super) fn num(value: f64) -> String {
    js::number(value).to_string()
}

pub(super) fn text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "-".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => num(number.as_f64().unwrap_or(0.0)),
        Some(other) => other.to_string(),
    }
}

pub(super) fn flag(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

/// L'empreinte d'une valeur (`fnv1a(canonical(…))`), « - » pour rien.
pub(super) fn print(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "-".to_owned(),
        Some(value) => fnv1a(&canonical_value(value)),
    }
}

pub(super) fn kept_mark(source: &Value) -> &'static str {
    if source.get("kept").is_some() { " kept" } else { "" }
}

/// Une source abrégée → la source entière (`sourceOf` du banc TypeScript).
pub(super) fn source_of(key: &str, spec: &Value, now_ms: f64) -> Value {
    let origin = spec["origin"]
        .as_str()
        .unwrap_or(if key.starts_with("jf:") { "library" } else { "plugin" });
    let expires = spec["expiresIn"].as_f64().map(|within| js::number(now_ms + within));
    let mut source = json!({ "trackKey": key, "url": format!("/src/{key}"), "origin": origin, "complete": true, "sizeBytes": null,
        "durationMs": spec["durationMs"], "format": spec["format"], "replayGain": null, "expiresAt": expires });
    if spec["kept"] == true {
        source["kept"] = json!({ "userId": "u" });
    }
    source
}

pub(super) fn engine_line(command: &Value) -> String {
    let (track, source) = (&command["track"], &command["source"]);
    match command["command"].as_str().unwrap_or("?") {
        "play" => format!(
            "play {} {} {}{}",
            text(track.get("key")),
            text(source.get("url")),
            text(command.get("startMs")),
            kept_mark(source)
        ),
        "setNext" => format!(
            "setNext {} {}{}",
            text(track.get("key")),
            text(source.get("url")),
            kept_mark(source)
        ),
        "seek" => format!("seek {}", text(command.get("positionMs"))),
        "setVolume" => format!("volume {}", text(command.get("volume"))),
        "setMuted" => format!("muted {}", flag(command["muted"] == true)),
        "swapSource" => format!(
            "swap {} {} {}{}",
            text(command.get("trackKey")),
            text(source.get("url")),
            text(source.get("trackKey")),
            kept_mark(source)
        ),
        other => other.to_owned(),
    }
}

//! La comparaison EXACTE d'une réponse à ce que le TypeScript a rendu, pour
//! les règles dont la sortie porte des flottants CALCULÉS (un rapport, une
//! moyenne).
//!
//! `serde_json` — sans son option `float_roundtrip`, que l'espace de travail
//! n'active pas — relit certains décimaux de 16 ou 17 chiffres à un cran près
//! (constaté : `0.9233333333333333` relu `0.9233333333333332`). Un fichier de
//! cas ne peut donc pas porter ces nombres tels quels : le test TypeScript les
//! écrit en texte (`"f64:<String(n)>"`), et la réponse du Rust s'y compare par
//! `String(n)` — au chiffre près, sans tolérance.

use serde::Serialize;
use serde_json::Value;

use crate::playback::js_number::js_number_string;

fn differ(actual: &Value, expected: &Value, path: &str) -> Option<String> {
    let mismatch = || Some(format!("{path} : {actual} au lieu de {expected}"));
    match (actual, expected) {
        (Value::Number(number), Value::String(text)) if text.starts_with("f64:") => {
            let written = number.as_f64().map(js_number_string).unwrap_or_default();
            if format!("f64:{written}") == *text {
                None
            } else {
                mismatch()
            }
        }
        (Value::Number(a), Value::Number(b)) => {
            if a.as_f64() == b.as_f64() {
                None
            } else {
                mismatch()
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return mismatch();
            }
            a.iter()
                .zip(b)
                .enumerate()
                .find_map(|(index, (a, b))| differ(a, b, &format!("{path}[{index}]")))
        }
        (Value::Object(a), Value::Object(b)) => {
            if a.len() != b.len() {
                return mismatch();
            }
            a.iter().find_map(|(key, value)| match b.get(key) {
                Some(other) => differ(value, other, &format!("{path}.{key}")),
                None => Some(format!("{path}.{key} : absent de ce que rend le TypeScript")),
            })
        }
        _ => {
            if actual == expected {
                None
            } else {
                mismatch()
            }
        }
    }
}

/// Affirme que `actual`, écrit en JSON, vaut `expected` — les flottants
/// calculés au chiffre près.
pub fn assert_exact<T: Serialize>(actual: &T, expected: &Value, name: &str) {
    let actual = serde_json::to_value(actual).unwrap_or(Value::Null);
    if let Some(difference) = differ(&actual, expected, "$") {
        panic!("{name} — {difference}");
    }
}

//! Comparer ce que rend le Rust à ce qu'a rendu le TypeScript, en JSON.
//!
//! La comparaison se fait sur le JSON ÉCRIT (et non sur des types relus) :
//! elle voit donc aussi un champ présent là où le TypeScript ne l'écrit pas,
//! et un `null` là où il est absent. Les nombres se comparent par leur valeur
//! (`320` vaut `320.0`) ; `NaN` et `Infinity` s'écrivent `null` des deux côtés.

use serde::Serialize;
use serde_json::Value;

/// Deux JSON qui disent la même chose à JavaScript.
pub(crate) fn json_matches(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Number(actual), Value::Number(expected)) => actual.as_f64() == expected.as_f64(),
        (Value::Array(actual), Value::Array(expected)) => {
            actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| json_matches(a, b))
        }
        (Value::Object(actual), Value::Object(expected)) => {
            actual.len() == expected.len()
                && actual
                    .iter()
                    .all(|(key, value)| expected.get(key).is_some_and(|other| json_matches(value, other)))
        }
        _ => actual == expected,
    }
}

/// Affirme que `actual`, écrit en JSON, vaut `expected` — en nommant le cas.
///
/// `actual` passe par son TEXTE avant d'être comparé, comme `expected` (lu du
/// fichier de cas) : `serde_json`, sans `float_roundtrip`, relit un nombre de
/// seize ou dix-sept chiffres à un bit près (« 9.999900001666651 » → …653).
/// Les deux côtés prennent ainsi le même chemin, et le même arrondi.
pub(crate) fn assert_json(actual: &impl Serialize, expected: &Value, name: &str) {
    let text = serde_json::to_string(actual).unwrap();
    let actual: Value = serde_json::from_str(&text).unwrap();
    assert!(
        json_matches(&actual, expected),
        "{name}\n  rust       : {actual}\n  typescript : {expected}"
    );
}

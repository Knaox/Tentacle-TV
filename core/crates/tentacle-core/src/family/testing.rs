//! Outils des tests de l'axe : comparer ce que rend une règle Rust à ce que
//! rendait le TypeScript, en JSON.

use serde::Serialize;
use serde_json::Value;

/// Ce qu'une règle rend, tel qu'il traverserait la porte.
pub fn json<T: Serialize>(value: T) -> Value {
    serde_json::to_value(value).expect("une réponse du cœur se sérialise")
}

/// Deux JSON égaux, les nombres comparés par leur VALEUR : JavaScript n'a
/// qu'un type de nombre (`8` et `8.0` y sont le même), serde en a deux.
pub fn same_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_json(a, b)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| same_json(value, other)))
        }
        _ => a == b,
    }
}

/// Arrête le test si la règle Rust ne rend pas ce que rend le TypeScript.
pub fn assert_parity(got: &Value, expected: &Value, name: &str) {
    assert!(
        same_json(got, expected),
        "parité rompue — {name}\n  Rust       : {got}\n  TypeScript : {expected}"
    );
}

// ── Un cœur d'essai, à l'heure voulue ──────────────────────────────────────

use crate::host::testing::{TEST_EPOCH_MS, TestHost};

/// L'hôte de doublures du socle, son horloge portée à `now_ms` (au plus tôt
/// l'heure de départ d'un test) ; elle s'avance ensuite par `host.advance`.
pub fn host_at(now_ms: i64) -> TestHost {
    let host = TestHost::new();
    if let Ok(ahead) = u64::try_from(now_ms - TEST_EPOCH_MS) {
        host.advance(ahead);
    }
    host
}

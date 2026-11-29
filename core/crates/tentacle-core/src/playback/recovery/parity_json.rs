//! Comparer ce que le Rust SÉRIALISE à ce que le TypeScript a rendu — la
//! forme exacte qui traversera la porte : mêmes clés (une clé absente n'est
//! pas une clé `null`), mêmes valeurs, les nombres comparés en `number`
//! (`5000` et `5000.0` sont le même nombre de JavaScript).

use serde::Serialize;
use serde_json::Value;

/// Deux valeurs JSON égales au sens de JavaScript.
pub(crate) fn same_json(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_json(x, y)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, x)| b.get(key).is_some_and(|y| same_json(x, y)))
        }
        _ => left == right,
    }
}

/// Affirme que `actual`, sérialisé, vaut `expected` ; nomme le cas sinon.
pub(crate) fn assert_same_json<T: Serialize>(actual: &T, expected: &Value, name: &str) {
    let actual = serde_json::to_value(actual).unwrap_or_else(|error| panic!("{name} : sérialisation — {error}"));
    assert!(
        same_json(&actual, expected),
        "{name}\n  rust       : {actual}\n  typescript : {expected}"
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn numbers_compare_as_javascript_numbers() {
        assert!(same_json(&json!({ "a": 5000.0 }), &json!({ "a": 5000 })));
        assert!(same_json(&json!([1, 2.5]), &json!([1.0, 2.5])));
        assert!(!same_json(&json!({ "a": 1 }), &json!({ "a": 2 })));
    }

    #[test]
    fn an_absent_key_is_not_a_null_key() {
        assert!(!same_json(&json!({ "a": null }), &json!({})));
        assert!(!same_json(&json!({}), &json!({ "a": null })));
        assert!(!same_json(&json!([1]), &json!([1, 2])));
    }
}

//! Les égalités des tests de parité du domaine (flottants exacts, JSON à la manière de JavaScript).

/// Deux flottants égaux, EXACTEMENT : le socle relit un flottant des cas communs tel qu'il est
/// écrit (`float_roundtrip`), la règle portée doit donc rendre le même nombre au bit près.
#[cfg(test)]
pub(crate) fn close(a: f64, b: f64) -> bool {
    a == b
}

/// Deux valeurs JSON disent-elles la même chose ? Les nombres se comparent en
/// flottants (`5` vaut `5.0`), une clé absente vaut `null` (`undefined` ne
/// s'écrit pas en JSON) : ce que le TypeScript a écrit dans un cas commun se
/// compare ainsi à ce que le Rust rend.
#[cfg(test)]
pub(crate) fn parity_eq(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => close(a, b),
            _ => false,
        },
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| parity_eq(a, b)),
        (Value::Object(a), Value::Object(b)) => a
            .keys()
            .chain(b.keys())
            .all(|key| parity_eq(a.get(key).unwrap_or(&Value::Null), b.get(key).unwrap_or(&Value::Null))),
        _ => a == b,
    }
}

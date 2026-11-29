//! Petites règles de JavaScript dont le moteur d'Octave dépendait : la vérité
//! d'une valeur, `??`, `Array.prototype.slice`, `Number.prototype.toString(36)`.
//! Les règles portées lisent leurs entrées COMME le TypeScript les lisait.

use serde_json::Value;

/// `!!value` : `undefined`, `null`, `false`, `0`, `NaN` et `""` sont faux.
pub fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// `value ?? null` : absent et `null` se valent.
pub fn present(value: Option<&Value>) -> Option<&Value> {
    value.filter(|inner| !inner.is_null())
}

/// `typeof value === "string"`.
pub fn text(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

/// `Number.isInteger(value)` : un nombre entier, même écrit `3.0`.
pub fn integer(value: Option<&Value>) -> Option<i64> {
    let number = value?.as_number()?;
    if let Some(int) = number.as_i64() {
        return Some(int);
    }
    let float = number.as_f64()?;
    (float.is_finite() && float.fract() == 0.0 && float.abs() < 9.0e15).then_some(float as i64)
}

/// `n.toString(36)`.
pub fn base36(mut number: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if number == 0 {
        return "0".to_owned();
    }
    let mut out = Vec::new();
    while number > 0 {
        out.push(DIGITS[(number % 36) as usize]);
        number /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// Les bornes de `list.slice(start, end)` : négatives, elles comptent depuis
/// la fin ; hors liste, elles sont ramenées dedans.
pub fn slice_bounds(len: usize, start: i64, end: i64) -> (usize, usize) {
    let clamp = |index: i64| -> usize {
        let len = len as i64;
        (if index < 0 {
            (len + index).max(0)
        } else {
            index.min(len)
        }) as usize
    };
    let (from, to) = (clamp(start), clamp(end));
    (from, to.max(from))
}

/// `Math.round` : la moitié va vers +∞ (`-2.5` → `-2`), pas loin de zéro.
pub fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Un nombre tel que JavaScript l'écrit en JSON : un entier s'il est entier
/// (`1`, jamais `1.0`), `null` s'il n'est pas fini.
pub fn number(value: f64) -> Value {
    if !value.is_finite() {
        Value::Null
    } else if value.fract() == 0.0 && value.abs() < 9.0e15 {
        Value::from(value as i64)
    } else {
        Value::from(value)
    }
}

/// `text.length` : en unités UTF-16, comme JavaScript les compte.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(0, max)` en unités UTF-16. Une coupe au milieu d'une paire
/// (un caractère hors du plan de base) laisse tomber le caractère entier :
/// JavaScript en gardait une moitié, illisible.
pub fn utf16_prefix(text: &str, max: usize) -> &str {
    let mut units = 0;
    for (index, c) in text.char_indices() {
        units += c.len_utf16();
        if units > max {
            return &text[..index];
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn truthiness_follows_javascript() {
        for falsy in [json!(null), json!(false), json!(0), json!(""), json!(0.0)] {
            assert!(!truthy(Some(&falsy)), "{falsy}");
        }
        for truthy_value in [json!("0"), json!([]), json!({}), json!(-1), json!(true)] {
            assert!(truthy(Some(&truthy_value)), "{truthy_value}");
        }
        assert!(!truthy(None));
    }

    #[test]
    fn base36_matches_to_string() {
        assert_eq!(base36(0), "0");
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
        assert_eq!(base36(1295), "zz");
    }

    #[test]
    fn slice_bounds_follow_array_slice() {
        assert_eq!(slice_bounds(5, 0, -1), (0, 4));
        assert_eq!(slice_bounds(5, 3, 99), (3, 5));
        assert_eq!(slice_bounds(5, -2, 5), (3, 5));
        assert_eq!(slice_bounds(5, 4, 2), (4, 4));
    }

    #[test]
    fn integers_accept_a_whole_float() {
        assert_eq!(integer(Some(&json!(3.0))), Some(3));
        assert_eq!(integer(Some(&json!(3.5))), None);
        assert_eq!(integer(Some(&json!("3"))), None);
    }

    #[test]
    fn lengths_count_utf16_units() {
        assert_eq!(utf16_len("é𝄞"), 3);
        assert_eq!(utf16_prefix("ab𝄞c", 3), "ab");
        assert_eq!(utf16_prefix("ab𝄞c", 4), "ab𝄞");
        assert_eq!(utf16_prefix("abc", 9), "abc");
    }

    #[test]
    fn round_sends_the_half_up() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(1.4), 1.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
    }
}

//! Les NOMBRES à la manière de JavaScript.
//!
//! Les règles d'origine calculent en `number` (flottant 64 bits) et écrivent
//! leurs paramètres par `String(n)`. Pour rendre EXACTEMENT la même chose,
//! le portage garde des `f64` et passe par ces pendants de `Math.round`, de
//! `Number.prototype.toString` et de la « véracité » d'un nombre.
//!
//! Rangé ici faute de pouvoir écrire dans `text.rs` (axe 1) : sa place
//! naturelle, si un autre axe en a besoin.

/// `Math.round` : au plus proche, la demie vers +∞ (`-2.5` → `-2`), là où
/// `f64::round` l'écarte de zéro.
pub fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Un nombre « vrai » au sens de JavaScript : ni 0, ni NaN.
pub fn js_truthy(value: f64) -> bool {
    value != 0.0 && !value.is_nan()
}

/// `value || …` sur un nombre facultatif : la valeur si elle est « vraie ».
pub fn truthy(value: Option<f64>) -> Option<f64> {
    value.filter(|number| js_truthy(*number))
}

/// `String(n)` — `Number::toString` d'ECMAScript : les chiffres les plus
/// courts qui redonnent le nombre, écrits sans exposant entre 1e-7 et 1e21.
pub fn js_number_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    if value < 0.0 {
        return format!("-{}", js_number_string(-value));
    }
    if value.is_infinite() {
        return "Infinity".to_owned();
    }
    // `{:e}` rend les chiffres les plus courts : « d.ddde±x ».
    let scientific = format!("{value:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    // `point` : le rang de la virgule dans `digits` (le « n » de la norme).
    let point = exponent + 1;
    if count <= point && point <= 21 {
        let zeros = usize::try_from(point - count).unwrap_or(0);
        return format!("{digits}{}", "0".repeat(zeros));
    }
    if 0 < point && point <= 21 {
        let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or(0));
        return format!("{whole}.{fraction}");
    }
    if -6 < point && point <= 0 {
        let zeros = usize::try_from(-point).unwrap_or(0);
        return format!("0.{}{digits}", "0".repeat(zeros));
    }
    let sign = if point - 1 < 0 { '-' } else { '+' };
    let magnitude = (point - 1).abs();
    let (first, rest) = digits.split_at(1);
    if rest.is_empty() {
        format!("{first}e{sign}{magnitude}")
    } else {
        format!("{first}.{rest}e{sign}{magnitude}")
    }
}

/// `text.length` : le nombre d'unités UTF-16, pas d'octets.
pub fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_sends_the_half_towards_positive_infinity() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(1920.4), 1920.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(js_round(-0.2), 0.0);
    }

    #[test]
    fn number_string_follows_ecmascript() {
        let cases: [(f64, &str); 14] = [
            (0.0, "0"),
            (-0.0, "0"),
            (8_384_000.0, "8384000"),
            (139_616_000.0, "139616000"),
            (1.5, "1.5"),
            (-12.25, "-12.25"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e21, "1e+21"),
            (1.5e21, "1.5e+21"),
            (123_456_789_012_345_680_000.0, "123456789012345680000"),
            (0.000_001, "0.000001"),
            (0.000_000_1, "1e-7"),
            (0.000_000_123, "1.23e-7"),
            (f64::INFINITY, "Infinity"),
        ];
        for (value, expected) in cases {
            assert_eq!(js_number_string(value), expected, "{value:e}");
        }
        assert_eq!(js_number_string(f64::NAN), "NaN");
        assert_eq!(js_number_string(f64::NEG_INFINITY), "-Infinity");
    }

    #[test]
    fn truthiness_and_length_are_those_of_javascript() {
        assert_eq!(truthy(Some(0.0)), None);
        assert_eq!(truthy(Some(f64::NAN)), None);
        assert_eq!(truthy(Some(1080.0)), Some(1080.0));
        assert_eq!(truthy(None), None);
        assert_eq!(js_length("aac,dts"), 7);
        assert_eq!(js_length("é😀"), 3);
    }
}

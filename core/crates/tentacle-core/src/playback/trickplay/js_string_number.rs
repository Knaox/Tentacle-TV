//! `Number(texte)` — la conversion d'une chaîne en nombre d'ECMAScript
//! (`StringToNumber`).
//!
//! Les largeurs d'un manifeste sont des CLÉS d'objet : la règle d'origine les
//! relit par `Number(clé)`. `str::parse::<f64>` n'en est pas le pendant : il
//! accepte « inf » et « nan », refuse les blancs autour, « 0x140 » et la
//! chaîne vide (qui vaut 0 en JavaScript).

use crate::text::js_trim;

/// `Number(text)` : NaN pour ce qui n'est pas un littéral numérique.
pub fn js_string_to_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    if let Some(value) = radix_literal(trimmed) {
        return value;
    }
    let (negative, unsigned) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let magnitude = if unsigned == "Infinity" {
        f64::INFINITY
    } else if is_decimal_literal(unsigned) {
        // La grammaire est vérifiée : Rust arrondit au plus proche, comme JS.
        unsigned.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    };
    if negative { -magnitude } else { magnitude }
}

/// `0x…`, `0o…`, `0b…` : sans signe, au moins un chiffre.
fn radix_literal(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'0' {
        return None;
    }
    let radix: u32 = match bytes[1] {
        b'x' | b'X' => 16,
        b'o' | b'O' => 8,
        b'b' | b'B' => 2,
        _ => return None,
    };
    let digits = &text[2..];
    if digits.is_empty() {
        return Some(f64::NAN);
    }
    let mut exact: u128 = 0;
    let mut wide = 0.0_f64;
    let mut fits = true;
    for character in digits.chars() {
        let Some(digit) = character.to_digit(radix) else {
            return Some(f64::NAN);
        };
        // Tant que la valeur tient dans 128 bits, la conversion finale est
        // l'arrondi exact ; au-delà, on accumule en flottant.
        match exact
            .checked_mul(u128::from(radix))
            .and_then(|value| value.checked_add(u128::from(digit)))
        {
            Some(value) if fits => exact = value,
            _ => fits = false,
        }
        wide = wide * f64::from(radix) + f64::from(digit);
    }
    Some(if fits { exact as f64 } else { wide })
}

/// `chiffres[.chiffres][e±chiffres]` ou `.chiffres[e±chiffres]`.
fn is_decimal_literal(text: &str) -> bool {
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], Some(&text[at + 1..])),
        None => (text, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (mantissa, ""),
    };
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(fraction) || (whole.is_empty() && fraction.is_empty()) {
        return false;
    }
    match exponent {
        None => true,
        Some(exponent) => {
            let unsigned = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            !unsigned.is_empty() && digits(unsigned)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_javascript_reads() {
        let cases: [(&str, f64); 16] = [
            ("320", 320.0),
            (" 320\n", 320.0),
            ("", 0.0),
            ("   ", 0.0),
            ("320.0", 320.0),
            ("0320", 320.0),
            (".5", 0.5),
            ("5.", 5.0),
            ("1e3", 1000.0),
            ("-1.5E-2", -0.015),
            ("0x140", 320.0),
            ("0b101", 5.0),
            ("0O17", 15.0),
            ("+7", 7.0),
            ("Infinity", f64::INFINITY),
            ("-Infinity", f64::NEG_INFINITY),
        ];
        for (text, expected) in cases {
            assert_eq!(js_string_to_number(text), expected, "{text:?}");
        }
    }

    #[test]
    fn refuses_what_javascript_refuses() {
        for text in [
            "abc", "320px", "1 2", ".", "e5", "1e", "1e+", "inf", "nan", "infinity", "+0x10", "0x", "0xg", "1_000",
            "--1", "1.2.3",
        ] {
            assert!(js_string_to_number(text).is_nan(), "{text:?}");
        }
    }
}

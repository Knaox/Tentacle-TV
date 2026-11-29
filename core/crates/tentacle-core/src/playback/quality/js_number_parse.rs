//! `Number(texte)` — la conversion d'une chaîne en nombre d'ECMAScript
//! (`StringToNumber`) : blancs de bord retirés, chaîne vide → 0, décimal avec
//! signe et exposant, `Infinity`, littéraux `0x` / `0o` / `0b` sans signe ;
//! tout le reste → NaN (« 12px », « 1,5 », « inf »).

use crate::text::js_trim;

/// `Number(value)` pour une chaîne ; `Number(null)` vaut 0.
pub fn js_number_from_text(value: Option<&str>) -> f64 {
    let Some(text) = value else {
        return 0.0;
    };
    let text = js_trim(text);
    if text.is_empty() {
        return 0.0;
    }
    if let Some(value) = radix_literal(text) {
        return value;
    }
    let (negative, body) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let magnitude = if body == "Infinity" {
        f64::INFINITY
    } else if is_unsigned_decimal(body) {
        // Rust lit le même décimal, arrondi au plus proche comme JavaScript.
        body.parse().unwrap_or(f64::NAN)
    } else {
        return f64::NAN;
    };
    if negative { -magnitude } else { magnitude }
}

/// `0x1F`, `0o17`, `0b11` (préfixe sans casse, jamais de signe) ; `None` : pas
/// un tel littéral. Un préfixe sans chiffre valide (« 0x », « 0b12 ») : NaN.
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
    // Bit à bit, pour arrondir au plus proche (au pair) comme JavaScript,
    // quelle que soit la longueur : 64 bits de tête, et un bit « reste ».
    let (mut mantissa, mut exponent, mut remainder) = (0_u64, 0_i32, false);
    for digit in digits.chars() {
        let Some(digit) = digit.to_digit(radix) else {
            return Some(f64::NAN);
        };
        for shift in (0..radix.trailing_zeros()).rev() {
            let bit = u64::from((digit >> shift) & 1);
            if mantissa >> 63 == 0 {
                mantissa = (mantissa << 1) | bit;
            } else {
                exponent = exponent.saturating_add(1);
                remainder |= bit == 1;
            }
        }
    }
    // Le « reste » posé sur le dernier bit : la conversion arrondit alors juste.
    let rounded = (mantissa | u64::from(remainder)) as f64;
    Some(rounded * 2_f64.powi(exponent))
}

/// `DecimalDigits [. DecimalDigits?] [Exposant]` ou `. DecimalDigits [Exposant]`.
fn is_unsigned_decimal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digits_from = |start: usize| bytes[start..].iter().take_while(|byte| byte.is_ascii_digit()).count();
    let whole = digits_from(0);
    let mut at = whole;
    let mut fraction = 0;
    if bytes.get(at) == Some(&b'.') {
        fraction = digits_from(at + 1);
        at += 1 + fraction;
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(bytes.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        let exponent = digits_from(at);
        if exponent == 0 {
            return false;
        }
        at += exponent;
    }
    at == bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_javascript_reads() {
        let cases: [(&str, f64); 14] = [
            ("", 0.0),
            (" 12 ", 12.0),
            ("\u{A0}12\u{FEFF}", 12.0),
            ("1e3", 1000.0),
            ("1.e3", 1000.0),
            ("+.5e1", 5.0),
            ("5.", 5.0),
            ("00012", 12.0),
            ("1E-2", 0.01),
            ("0x10", 16.0),
            ("0X1f", 31.0),
            ("0b11", 3.0),
            ("0o17", 15.0),
            ("-Infinity", f64::NEG_INFINITY),
        ];
        for (text, expected) in cases {
            assert_eq!(js_number_from_text(Some(text)), expected, "{text:?}");
        }
        assert_eq!(js_number_from_text(None), 0.0);
        assert!(js_number_from_text(Some("-0")).is_sign_negative());
        assert_eq!(js_number_from_text(Some("1e1000")), f64::INFINITY);
        // 68 bits : arrondi au plus proche, comme JavaScript.
        assert_eq!(
            js_number_from_text(Some("0xFFFFFFFFFFFFFFFFF")),
            295_147_905_179_352_830_000.0
        );
        assert_eq!(js_number_from_text(Some("9007199254740993")), 9_007_199_254_740_992.0);
    }

    #[test]
    fn everything_else_is_nan() {
        for text in [
            "12px", "1,5", "1_000", "infinity", "inf", "NaN", "1e", ".e3", ".", "+", "-", "0x", "-0x10", "0b12", "0o8",
            "1 2", "１２",
        ] {
            assert!(js_number_from_text(Some(text)).is_nan(), "{text:?}");
        }
    }
}

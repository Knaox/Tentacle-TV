//! `Number(texte)` à la manière de JavaScript (`StringToNumber` d'ECMAScript) :
//! les blancs de bord sautés, la chaîne vide vaut 0, `Infinity` à la casse
//! près, un décimal avec exposant, un entier `0x` / `0o` / `0b` sans signe —
//! et NaN pour tout le reste (`12px`, `1_000`, `infinity`, `--5`).

use crate::text::js_trim;

/// `Number(text)`.
pub fn js_number(text: &str) -> f64 {
    let literal = js_trim(text);
    if literal.is_empty() {
        return 0.0;
    }
    if let Some(value) = non_decimal(literal) {
        return value;
    }
    let (negative, unsigned) = match literal.as_bytes()[0] {
        b'-' => (true, &literal[1..]),
        b'+' => (false, &literal[1..]),
        _ => (false, literal),
    };
    let magnitude = if unsigned == "Infinity" {
        f64::INFINITY
    } else if is_decimal_literal(unsigned) {
        // Rust et JavaScript arrondissent tous deux au flottant le plus proche.
        unsigned.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    };
    if negative { -magnitude } else { magnitude }
}

/// `DecimalDigits . DecimalDigits? Exp?` | `. DecimalDigits Exp?` | `DecimalDigits Exp?`.
fn is_decimal_literal(text: &str) -> bool {
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], Some(&text[at + 1..])),
        None => (text, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (mantissa, None),
    };
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let mantissa_ok = digits(whole)
        && fraction.is_none_or(digits)
        && (!whole.is_empty() || fraction.is_some_and(|fraction| !fraction.is_empty()));
    let exponent_ok = exponent.is_none_or(|exponent| {
        let unsigned = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        !unsigned.is_empty() && digits(unsigned)
    });
    mantissa_ok && exponent_ok
}

/// `0x…`, `0o…`, `0b…` : `None` si ce n'en est pas un, NaN s'il est mal formé.
fn non_decimal(literal: &str) -> Option<f64> {
    let bits_per_digit = match literal.as_bytes().get(..2)? {
        b"0x" | b"0X" => 4,
        b"0o" | b"0O" => 3,
        b"0b" | b"0B" => 1,
        _ => return None,
    };
    let digits = &literal[2..];
    let radix = 1_u32 << bits_per_digit;
    if digits.is_empty() || !digits.chars().all(|digit| digit.is_digit(radix)) {
        return Some(f64::NAN);
    }
    // Les bits de l'entier, du poids fort au poids faible, sans zéros de tête.
    let bits: Vec<bool> = digits
        .chars()
        .filter_map(|digit| digit.to_digit(radix))
        .flat_map(|digit| (0..bits_per_digit).rev().map(move |bit| digit >> bit & 1 == 1))
        .skip_while(|bit| !bit)
        .collect();
    Some(round_bits(&bits))
}

/// L'entier écrit par ces bits, arrondi au flottant le plus proche (la demie au pair).
fn round_bits(bits: &[bool]) -> f64 {
    const MANTISSA: usize = 53;
    let kept = &bits[..bits.len().min(MANTISSA)];
    let mut mantissa = kept.iter().fold(0_u64, |value, bit| value << 1 | u64::from(*bit));
    let dropped = &bits[kept.len()..];
    if let Some((half, rest)) = dropped.split_first()
        && *half
        && (rest.iter().any(|bit| *bit) || mantissa & 1 == 1)
    {
        mantissa += 1;
    }
    // Une mantisse de 53 bits au plus (ou 2^53 après l'arrondi) est exacte en flottant.
    let exponent = i32::try_from(dropped.len()).unwrap_or(i32::MAX);
    let value = mantissa as f64;
    if exponent > 1023 {
        f64::INFINITY
    } else {
        value * 2_f64.powi(exponent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_follows_string_to_number() {
        let cases: [(&str, f64); 22] = [
            ("", 0.0),
            ("  \n", 0.0),
            (" 12 ", 12.0),
            ("\u{feff}240\u{a0}", 240.0),
            ("+5", 5.0),
            ("-5", -5.0),
            (".5", 0.5),
            ("5.", 5.0),
            ("5.e3", 5000.0),
            ("1e3", 1000.0),
            ("1E-2", 0.01),
            ("139616000", 139_616_000.0),
            ("0.1", 0.1),
            ("1e400", f64::INFINITY),
            ("Infinity", f64::INFINITY),
            ("-Infinity", f64::NEG_INFINITY),
            ("0x10", 16.0),
            ("0XfF", 255.0),
            ("0o17", 15.0),
            ("0b101", 5.0),
            ("0x20000000000001", 9_007_199_254_740_992.0),
            ("0x20000000000003", 9_007_199_254_740_996.0),
        ];
        for (text, expected) in cases {
            assert_eq!(js_number(text), expected, "{text:?}");
        }
    }

    #[test]
    fn anything_else_is_nan() {
        for text in [
            "12px",
            "1_000",
            "infinity",
            "INFINITY",
            "--5",
            "+-5",
            ".",
            "e3",
            "1e",
            "1e+",
            "-0x10",
            "+0b1",
            "0x",
            "0b2",
            "0o8",
            "1 2",
            "٣",
            "NaN",
            "1.2.3",
            "5e3.2",
            "- 5",
            "Infinity5",
        ] {
            assert!(js_number(text).is_nan(), "{text:?}");
        }
    }

    #[test]
    fn a_negative_zero_keeps_its_sign() {
        assert!(js_number("-0").is_sign_negative());
        assert_eq!(js_number("-0"), 0.0);
    }
}

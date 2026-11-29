//! `parseFloat(texte)` à la manière de JavaScript (ECMAScript, `parseFloat`).
//!
//! Là où `Number(texte)` (`trickplay::js_string_to_number`) exige un littéral
//! entier, `parseFloat` lit le plus long PRÉFIXE qui soit un décimal : les
//! blancs de tête sautés, un signe, `Infinity` (à la casse près), des chiffres
//! avec virgule et exposant facultatifs — et s'arrête au premier caractère
//! qui n'en est pas (`1.5s` → 1,5 ; `0x10` → 0 ; `1e` → 1). Rien de lisible : NaN.

use crate::text::is_js_whitespace;

/// Le nombre de chiffres ASCII (`\d`) en tête du texte.
pub(super) fn leading_digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// La longueur du plus long préfixe `chiffres[.chiffres][e±chiffres]` ou
/// `.chiffres[e±chiffres]` ; 0 : aucun.
fn decimal_prefix(text: &str) -> usize {
    let bytes = text.as_bytes();
    let whole = leading_digits(text);
    let mut end = whole;
    let mut fraction = 0;
    if bytes.get(end) == Some(&b'.') {
        fraction = leading_digits(&text[end + 1..]);
        // « 5. » se lit (5), « . » seul non.
        if whole > 0 || fraction > 0 {
            end += 1 + fraction;
        }
    }
    if whole == 0 && fraction == 0 {
        return 0;
    }
    // L'exposant ne compte que s'il a au moins un chiffre.
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let digits = leading_digits(&text[end + 1 + sign..]);
        if digits > 0 {
            end += 1 + sign + digits;
        }
    }
    end
}

/// `parseFloat(text)`.
pub(super) fn js_parse_float(text: &str) -> f64 {
    let rest = text.trim_start_matches(is_js_whitespace);
    let (negative, unsigned) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let magnitude = if unsigned.starts_with("Infinity") {
        f64::INFINITY
    } else {
        match decimal_prefix(unsigned) {
            0 => f64::NAN,
            // La grammaire est vérifiée : Rust arrondit au plus proche, comme JavaScript.
            end => unsigned[..end].parse::<f64>().unwrap_or(f64::NAN),
        }
    };
    if negative { -magnitude } else { magnitude }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_the_longest_decimal_prefix() {
        let cases: [(&str, f64); 24] = [
            ("1.000", 1.0),
            ("04.500", 4.5),
            (" 12abc", 12.0),
            ("\u{feff}\n7", 7.0),
            ("1.5s", 1.5),
            ("5.", 5.0),
            (".5", 0.5),
            ("-.5", -0.5),
            ("+3", 3.0),
            ("1e3", 1000.0),
            ("1E-2x", 0.01),
            ("1e", 1.0),
            ("1e+", 1.0),
            ("1.e2", 100.0),
            ("0x10", 0.0),
            ("1_000", 1.0),
            ("1,5", 1.0),
            ("1.2.3", 1.2),
            ("Infinity", f64::INFINITY),
            ("-Infinityx", f64::NEG_INFINITY),
            ("1e400", f64::INFINITY),
            ("0.1", 0.1),
            ("59.9999", 59.9999),
            ("00000000000000000000001", 1.0),
        ];
        for (text, expected) in cases {
            assert_eq!(js_parse_float(text), expected, "{text:?}");
        }
        assert!(js_parse_float("-0").is_sign_negative());
    }

    #[test]
    fn anything_else_is_nan() {
        for text in [
            "", " ", ".", "-", "+", "e3", ".e3", "abc", "infinity", "INFINITY", "--1", "+-1", "- 1", "NaN", ",5", "٣",
        ] {
            assert!(js_parse_float(text).is_nan(), "{text:?}");
        }
    }
}

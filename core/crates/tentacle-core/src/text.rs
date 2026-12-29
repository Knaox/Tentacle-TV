//! Petites règles de texte à la manière de JavaScript.
//!
//! Le moteur d'avant est en TypeScript : pour qu'une règle portée rende
//! EXACTEMENT la même chose, ses primitives (`trim`, `parseInt`) doivent se
//! comporter comme celles de JavaScript, pas comme celles de Rust.
//!
//! Et les FORMATS que toutes les apps partagent (audit H-10) : `clock` (l'horloge d'un média),
//! `calendar` (le calendrier civil), `when` (les dates écrites comme `Intl`), `measure` (les durées et les tailles),
//! `said` (ce que le moteur fait dire à l'interface).

pub mod calendar;
pub mod clock;
pub mod door;
pub mod measure;
pub mod said;
pub mod when;

/// Les blancs de JavaScript (`WhiteSpace` et `LineTerminator` d'ECMAScript) —
/// ce que `String.prototype.trim` retire. Diffère de `char::is_whitespace` :
/// U+FEFF en est, U+0085 n'en est pas.
pub fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// `String.prototype.trim`.
pub fn js_trim(value: &str) -> &str {
    value.trim_matches(is_js_whitespace)
}

/// `Number.parseInt(value, 10) || 0` : les blancs de tête sont sautés, un
/// signe est accepté, puis les chiffres de tête ; rien de lisible vaut 0.
/// Au-delà de ce que tient un `i64`, la valeur sature (JavaScript passerait
/// en flottant : aucun numéro de version n'y arrive).
pub fn js_parse_int_or_zero(value: &str) -> i64 {
    let rest = value.trim_start_matches(is_js_whitespace);
    let (negative, digits) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let mut total: i64 = 0;
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            break;
        }
        total = total.saturating_mul(10).saturating_add(i64::from(byte - b'0'));
    }
    if negative { -total } else { total }
}

/// `encodeURIComponent` : tout est encodé en `%XX` (UTF-8), sauf les lettres
/// et chiffres ASCII et `- _ . ! ~ * ' ( )`.
pub fn encode_uri_component(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[usize::from(byte >> 4)] as char);
            encoded.push(HEX[usize::from(byte & 0x0f)] as char);
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_components_are_encoded_like_javascript() {
        assert_eq!(encode_uri_component("Knaox test"), "Knaox%20test");
        assert_eq!(encode_uri_component("é/?&=+#"), "%C3%A9%2F%3F%26%3D%2B%23");
        assert_eq!(encode_uri_component("a-b_c.d!e~f*g'h(i)"), "a-b_c.d!e~f*g'h(i)");
        assert_eq!(encode_uri_component("🎬"), "%F0%9F%8E%AC");
    }

    #[test]
    fn trim_follows_javascript_whitespace() {
        assert_eq!(js_trim("\u{FEFF} 1.2.3\u{00A0}\n"), "1.2.3");
        // U+0085 n'est pas un blanc de JavaScript : il reste.
        assert_eq!(js_trim("\u{0085}x"), "\u{0085}x");
    }

    #[test]
    fn parse_int_reads_the_leading_digits_only() {
        assert_eq!(js_parse_int_or_zero("24"), 24);
        assert_eq!(js_parse_int_or_zero(" 7rc1"), 7);
        assert_eq!(js_parse_int_or_zero("preview"), 0);
        assert_eq!(js_parse_int_or_zero(""), 0);
        assert_eq!(js_parse_int_or_zero("-3"), -3);
        assert_eq!(js_parse_int_or_zero("99999999999999999999999"), i64::MAX);
    }
}

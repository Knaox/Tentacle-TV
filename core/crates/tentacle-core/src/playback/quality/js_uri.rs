//! `decodeURIComponent` et `encodeURIComponent` d'ECMAScript.
//!
//! Le décodage REFUSE ce que JavaScript refuse (`URIError`) : un `%` sans deux
//! chiffres hexadécimaux, ou des octets qui ne font pas de l'UTF-8 valide. Un
//! `+` reste un `+` : ce n'est pas le décodage d'un formulaire.

use std::fmt::Write;

/// `decodeURIComponent` a levé `URIError` : un `%` mal formé dans l'URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MalformedUri;

impl MalformedUri {
    /// Le code du refus, pour la porte.
    pub const CODE: &'static str = "malformed_uri";
}

/// L'octet d'un `%XX` qui commence à `at`.
fn escaped_byte(bytes: &[u8], at: usize) -> Result<u8, MalformedUri> {
    let hex = |byte: Option<&u8>| byte.and_then(|byte| char::from(*byte).to_digit(16)).ok_or(MalformedUri);
    if bytes.get(at) != Some(&b'%') {
        return Err(MalformedUri);
    }
    let value = hex(bytes.get(at + 1))? * 16 + hex(bytes.get(at + 2))?;
    u8::try_from(value).map_err(|_| MalformedUri)
}

/// `decodeURIComponent(text)`.
pub fn js_decode_uri_component(text: &str) -> Result<String, MalformedUri> {
    let bytes = text.as_bytes();
    let mut decoded = String::with_capacity(text.len());
    let mut at = 0;
    let mut plain_from = 0;
    while at < bytes.len() {
        if bytes[at] != b'%' {
            at += 1;
            continue;
        }
        decoded.push_str(&text[plain_from..at]);
        let first = escaped_byte(bytes, at)?;
        // Le premier octet dit la longueur de la séquence UTF-8.
        let length = match first {
            0x00..=0x7F => 1,
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF7 => 4,
            _ => return Err(MalformedUri),
        };
        let mut sequence = [first, 0, 0, 0];
        for (offset, slot) in sequence.iter_mut().enumerate().take(length).skip(1) {
            *slot = escaped_byte(bytes, at + offset * 3)?;
        }
        // Surlong, demi-codet, au-delà de U+10FFFF, suite mal formée : refusés.
        decoded.push_str(std::str::from_utf8(&sequence[..length]).map_err(|_| MalformedUri)?);
        at += length * 3;
        plain_from = at;
    }
    decoded.push_str(&text[plain_from..]);
    Ok(decoded)
}

/// `encodeURIComponent(text)` : tout sauf `A-Z a-z 0-9 - _ . ! ~ * ' ( )`
/// part en `%XX`, octet UTF-8 par octet, en majuscules.
pub fn js_encode_uri_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            // Écrire dans une `String` n'échoue jamais.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_escapes_as_utf8_and_leaves_the_rest() {
        assert_eq!(js_decode_uri_component("a%20b+c").as_deref(), Ok("a b+c"));
        assert_eq!(js_decode_uri_component("%C3%A9t%c3%a9").as_deref(), Ok("été"));
        assert_eq!(js_decode_uri_component("%F0%9F%98%80").as_deref(), Ok("😀"));
        assert_eq!(js_decode_uri_component("déjà %2C").as_deref(), Ok("déjà ,"));
        assert_eq!(js_decode_uri_component("").as_deref(), Ok(""));
        assert_eq!(js_decode_uri_component("%00").as_deref(), Ok("\0"));
    }

    #[test]
    fn refuses_what_javascript_refuses() {
        for text in [
            "%",
            "%2",
            "%zz",
            "%C3",
            "%C3%28",
            "%C3A9",
            "%80",
            "%FF",
            "%C0%80",
            "%ED%A0%80",
            "%F8%88%80%80%80",
            "%E2%82",
            "%F4%90%80%80",
            "a%é",
        ] {
            assert_eq!(js_decode_uri_component(text), Err(MalformedUri), "{text:?}");
        }
    }

    #[test]
    fn encodes_everything_but_the_unreserved_marks() {
        assert_eq!(js_encode_uri_component("hevc,h264"), "hevc%2Ch264");
        assert_eq!(js_encode_uri_component("a b&c=d/é"), "a%20b%26c%3Dd%2F%C3%A9");
        assert_eq!(js_encode_uri_component("-_.!~*'()Az09"), "-_.!~*'()Az09");
        assert_eq!(js_encode_uri_component("😀+"), "%F0%9F%98%80%2B");
    }
}

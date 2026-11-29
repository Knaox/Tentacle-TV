//! La chaîne de requête d'une URL, encodée comme `URLSearchParams`
//! (`application/x-www-form-urlencoded`) : lettres, chiffres et `*-._`
//! gardés, l'espace en `+`, le reste en `%XX` sur ses octets UTF-8.

use crate::playback::plan::Params;

fn encode_into(target: &mut String, value: &str) {
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => target.push(char::from(byte)),
            b' ' => target.push('+'),
            _ => target.push_str(&format!("%{byte:02X}")),
        }
    }
}

/// `new URLSearchParams(params).toString()`.
pub fn form_query(params: &Params) -> String {
    let mut query = String::new();
    for (key, value) in params.iter() {
        if !query.is_empty() {
            query.push('&');
        }
        encode_into(&mut query, key);
        query.push('=');
        encode_into(&mut query, value);
    }
    query
}

/// `encodeURIComponent(value)` : garde en plus `!~'()`, et l'espace devient `%20`.
pub fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

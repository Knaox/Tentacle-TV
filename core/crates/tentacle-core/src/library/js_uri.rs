//! `encodeURIComponent`, à la manière de JavaScript.

/// Tout est encodé (UTF-8, `%XX`) sauf les lettres et chiffres ASCII et
/// `- _ . ! ~ * ' ( )`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_characters_and_accents_are_escaped() {
        assert_eq!(encode_uri_component("s 2/é"), "s%202%2F%C3%A9");
        assert_eq!(encode_uri_component("a-b_c.d!e~f*g'h(i)"), "a-b_c.d!e~f*g'h(i)");
    }
}

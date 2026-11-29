//! `new URLSearchParams(query)` à la manière du navigateur (la norme URL du
//! WHATWG, « application/x-www-form-urlencoded parsing ») : un `?` de tête
//! retiré, les paires séparées par `&`, le nom avant le premier `=`, `+` pour
//! l'espace, les `%xx` décodés (un `%` mal formé reste tel quel), puis l'UTF-8
//! lu avec remplacement (U+FFFD).

/// Les paires de la requête, dans l'ordre, doublons compris.
pub fn js_url_search_params(query: &str) -> Vec<(String, String)> {
    let query = query.strip_prefix('?').unwrap_or(query);
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (form_decode(name), form_decode(value))
        })
        .collect()
}

fn form_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        let escaped = (byte == b'%')
            .then(|| bytes.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| Some(hex_value(hex[0])? << 4 | hex_value(hex[1])?));
        match escaped {
            Some(value) => {
                decoded.push(value);
                at += 3;
            }
            None => {
                decoded.push(if byte == b'+' { b' ' } else { byte });
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).and_then(|digit| u8::try_from(digit).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(query: &str) -> Vec<(String, String)> {
        js_url_search_params(query)
    }

    fn pair(name: &str, value: &str) -> (String, String) {
        (name.to_owned(), value.to_owned())
    }

    #[test]
    fn pairs_are_read_as_a_browser_reads_them() {
        assert_eq!(pairs(""), []);
        assert_eq!(pairs("?a=1&b=2"), [pair("a", "1"), pair("b", "2")]);
        assert_eq!(
            pairs("a=1&&b&=c&d=e=f"),
            [pair("a", "1"), pair("b", ""), pair("", "c"), pair("d", "e=f")]
        );
        assert_eq!(pairs("Video+Codec=hevc%2Ch264"), [pair("Video Codec", "hevc,h264")]);
        // Un seul `?` de tête est retiré ; les doublons restent, dans l'ordre.
        assert_eq!(pairs("??a=1&a=2"), [pair("?a", "1"), pair("a", "2")]);
    }

    #[test]
    fn a_malformed_escape_stays_and_bad_utf8_is_replaced() {
        assert_eq!(
            pairs("a=100%&b=%zz&c=%4"),
            [pair("a", "100%"), pair("b", "%zz"), pair("c", "%4")]
        );
        assert_eq!(pairs("%C3%A9=%E2%82%AC"), [pair("é", "€")]);
        assert_eq!(pairs("a=%FF%41"), [pair("a", "\u{fffd}A")]);
        // Un `+` écrit `%2B` reste un plus.
        assert_eq!(pairs("a=1%2B1"), [pair("a", "1+1")]);
    }
}

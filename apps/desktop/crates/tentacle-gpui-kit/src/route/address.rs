//! L'ADRESSE d'une page : son chemin, sa requête et son ancre, comme l'URL du web. La requête se
//! DÉCODE à la lecture et s'ENCODE à l'écriture comme `URLSearchParams` (`+` pour l'espace, `%XX`
//! pour le reste) : une recherche « a&b #1 été » survit à l'aller-retour.

/// Décode une clé ou une valeur de requête (`+` → espace, `%XX` → l'octet ; UTF-8 tolérant).
fn decode(text: &str) -> String {
    let hex = |byte: u8| (byte as char).to_digit(16);
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let pair = bytes
            .get(index + 1)
            .copied()
            .and_then(hex)
            .zip(bytes.get(index + 2).copied().and_then(hex));
        match (bytes[index], pair) {
            (b'+', _) => out.push(b' '),
            (b'%', Some((high, low))) => {
                out.push((high * 16 + low) as u8);
                index += 2;
            }
            (byte, _) => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Encode une clé ou une valeur de requête comme `URLSearchParams` (`application/x-www-form-urlencoded`).
fn encode(text: &str, out: &mut String) {
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => out.push(byte as char),
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
}

/// Une adresse de l'app : son chemin et sa requête, comme l'URL du web.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub path: String,
    /// Les paires `clé=valeur` de la requête, dans l'ordre.
    pub query: Vec<(String, String)>,
    /// L'ancre (`#tmdb`), sans le dièse ; vide sinon.
    pub hash: String,
}

impl Route {
    pub fn parse(address: &str) -> Self {
        let (rest, hash) = address.split_once('#').unwrap_or((address, ""));
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let query = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                (decode(key), decode(value))
            })
            .collect();
        let path = if path.is_empty() {
            "/".to_owned()
        } else {
            path.to_owned()
        };
        Self {
            path,
            query,
            hash: hash.to_owned(),
        }
    }

    pub fn query_value(&self, key: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// L'adresse entière, telle que le web l'écrit.
    pub fn address(&self) -> String {
        let mut out = self.path.clone();
        for (index, (key, value)) in self.query.iter().enumerate() {
            out.push(if index == 0 { '?' } else { '&' });
            encode(key, &mut out);
            if !value.is_empty() {
                out.push('=');
                encode(value, &mut out);
            }
        }
        if !self.hash.is_empty() {
            out.push('#');
            out.push_str(&self.hash);
        }
        out
    }
}

impl From<&str> for Route {
    fn from(address: &str) -> Self {
        Self::parse(address)
    }
}

impl From<String> for Route {
    fn from(address: String) -> Self {
        Self::parse(&address)
    }
}

#[cfg(test)]
mod tests {
    use super::Route;

    #[test]
    fn la_requete_s_encode_et_se_decode_comme_le_web() {
        let route = Route::parse("/search?q=a%26b+%231+%C3%A9t%C3%A9");
        assert_eq!(route.query_value("q"), Some("a&b #1 été"));
        assert_eq!(route.address(), "/search?q=a%26b+%231+%C3%A9t%C3%A9");
        assert_eq!(
            Route::parse("/s?q=100%").query_value("q"),
            Some("100%"),
            "un % orphelin reste"
        );
    }

    #[test]
    fn an_address_keeps_its_query_and_its_anchor() {
        let route = Route::parse("/admin/metadata?tab=keys&dry#tmdb");
        assert_eq!(route.path, "/admin/metadata");
        assert_eq!(route.query_value("tab"), Some("keys"));
        assert_eq!(route.query_value("dry"), Some(""));
        assert_eq!(route.hash, "tmdb");
        assert_eq!(route.address(), "/admin/metadata?tab=keys&dry#tmdb");
        assert_eq!(Route::parse("").path, "/");
    }
}

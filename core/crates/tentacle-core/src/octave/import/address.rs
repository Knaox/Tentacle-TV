//! Une ADRESSE http(s) lue comme `new URL()` la lit, pour les seuls besoins de la liste fermée des liens
//! d'import (`musicImport.ts`) : l'hôte (en minuscules), le port, le chemin (`.` et `..` résolus), la
//! requête, et la présence d'un nom ou d'un mot de passe. Portable (le moteur tourne aussi en wasm, sans
//! la crate `url`). Tout ce qui n'est pas une adresse http(s) bien formée : `None`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub scheme: String,
    pub host: String,
    /// Le port écrit, s'il diffère du port par défaut du schéma (comme `URL.port`).
    pub port: Option<u16>,
    /// Le chemin, `/` au moins, segments `.` et `..` résolus.
    pub path: String,
    /// La requête, sans `?`.
    pub query: Option<String>,
    pub has_credentials: bool,
}

impl Address {
    /// `URL.origin` : `https://hôte[:port]`.
    pub fn origin(&self) -> String {
        match self.port {
            Some(port) => format!("{}://{}:{port}", self.scheme, self.host),
            None => format!("{}://{}", self.scheme, self.host),
        }
    }

    /// Les segments non vides du chemin.
    pub fn segments(&self) -> Vec<&str> {
        self.path.split('/').filter(|part| !part.is_empty()).collect()
    }

    /// `URL.searchParams.get(name)` (sans décodage : les identifiants cherchés n'en ont pas besoin).
    pub fn param(&self, name: &str) -> Option<&str> {
        self.query.as_deref()?.split('&').find_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (key == name).then_some(value)
        })
    }
}

fn default_port(scheme: &str) -> u16 {
    if scheme == "https" { 443 } else { 80 }
}

/// Le chemin normalisé : `.` retirés, `..` remonte d'un segment (jamais au-dessus de la racine).
fn normalized(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let parts: Vec<&str> = path.split('/').skip(1).collect();
    let last = parts.len().saturating_sub(1);
    for (index, part) in parts.iter().enumerate() {
        match *part {
            "." | "%2e" | "%2E" => {
                if index == last {
                    out.push("");
                }
            }
            ".." | "%2e%2e" | "%2E%2E" | ".%2e" | "%2e." => {
                out.pop();
                if index == last {
                    out.push("");
                }
            }
            other => out.push(other),
        }
    }
    format!("/{}", out.join("/"))
}

/// Lit une adresse http(s) ; espaces de tête et de fin retirés (comme `raw.trim()`).
pub fn parse(raw: &str) -> Option<Address> {
    let text = raw.trim();
    let (scheme, rest) = text.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let rest = rest.split('#').next().unwrap_or("");
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);
    let (credentials, host_port) = match authority.rsplit_once('@') {
        Some((credentials, host_port)) => (!credentials.is_empty(), host_port),
        None => (false, authority),
    };
    let (host, port) = match host_port
        .rsplit_once(':')
        .filter(|(host, _)| !host.ends_with(']') || host.contains('['))
    {
        Some((host, port)) if !port.is_empty() => (host, Some(port.parse::<u16>().ok()?)),
        Some((host, _)) => (host, None),
        None => (host_port, None),
    };
    let host = host.to_ascii_lowercase();
    let valid = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '[' | ']' | ':');
    if host.is_empty() || !host.chars().all(valid) {
        return None;
    }
    let (path, query) = match tail.split_once('?') {
        Some((path, query)) => (path, Some(query.to_owned())),
        None => (tail, None),
    };
    let path = if path.is_empty() {
        "/".to_owned()
    } else {
        normalized(path)
    };
    Some(Address {
        port: port.filter(|port| *port != default_port(&scheme)),
        scheme,
        host,
        path,
        query,
        has_credentials: credentials,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_like_the_browser() {
        let address = parse("  HTTPS://Open.Spotify.COM:443/playlist/abc?si=1#x ").expect("lue");
        assert_eq!(address.host, "open.spotify.com");
        assert_eq!(address.port, None);
        assert_eq!(address.origin(), "https://open.spotify.com");
        assert_eq!(address.segments(), ["playlist", "abc"]);
        assert_eq!(address.param("si"), Some("1"));
        let local = parse("http://192.0.2.1:3001/app/octave/share/x").expect("lue");
        assert_eq!(local.origin(), "http://192.0.2.1:3001");
        assert_eq!(
            parse("https://open.spotify.com/playlist/../../x").expect("lue").path,
            "/x"
        );
        assert!(parse("https://user:pw@host.example/").expect("lue").has_credentials);
    }

    #[test]
    fn refuses_what_is_not_http() {
        for raw in [
            "file:///etc/passwd",
            "ftp://www.deezer.com/playlist/1",
            "pas un lien",
            "https://",
            "https://a b/",
        ] {
            assert_eq!(parse(raw), None, "{raw}");
        }
    }
}

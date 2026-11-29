//! Les CANDIDATS d'une adresse tapée — à la manière des clients Jellyfin
//! officiels (`AddressCandidateHelper` du SDK Kotlin, relevé le 12/11) : un
//! schéma absent est essayé en https PUIS en http ; un port absent, avec les
//! ports courants de Jellyfin (8096 en http, 8920 en https).
//!
//! `exemple.com`       → https://exemple.com, https://exemple.com:8096,
//!                        https://exemple.com:8920, http://exemple.com,
//!                        http://exemple.com:8096
//! `hote:8096`         → https://hote:8096, http://hote:8096
//! `http://hote`       → http://hote, http://hote:8096
//! `https://hote/jf`   → https://hote/jf (le chemin d'un mandataire est gardé)
//!
//! Règle pure : rien ne part sur le réseau ici (`probe` essaie, `rank` classe).

/// Le plus de candidats qu'une adresse produit.
const MAX_CANDIDATES: usize = 6;

/// Les adresses à essayer pour `input`, dans l'ordre ; vide si la saisie n'est
/// pas une adresse (vide, espaces, schéma étranger).
pub fn address_candidates(input: &str) -> Vec<String> {
    let trimmed = input.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return Vec::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    let (schemes, rest): (&[&str], &str) = if lower.starts_with("https://") {
        (&["https"], &trimmed[8..])
    } else if lower.starts_with("http://") {
        (&["http"], &trimmed[7..])
    } else if lower.contains("://") {
        return Vec::new();
    } else {
        (&["https", "http"], trimmed)
    };
    let (authority, path) = match rest.find('/') {
        Some(at) => (&rest[..at], rest[at..].trim_end_matches('/')),
        None => (rest, ""),
    };
    if authority.is_empty() || authority.contains('@') || authority.ends_with(':') {
        return Vec::new();
    }
    let has_port = port_of(authority).is_some();
    let mut candidates = Vec::new();
    for scheme in schemes {
        let mut push = |authority: &str| {
            let url = format!("{scheme}://{authority}{path}");
            if !candidates.contains(&url) {
                candidates.push(url);
            }
        };
        push(authority);
        // Un chemin dit un mandataire : ses ports sont les siens, rien n'est ajouté.
        if has_port || !path.is_empty() {
            continue;
        }
        push(&format!("{authority}:8096"));
        if *scheme == "https" {
            push(&format!("{authority}:8920"));
        }
    }
    candidates.truncate(MAX_CANDIDATES);
    candidates
}

/// Le port écrit dans `host:port` ou `[v6]:port`, s'il y en a un.
fn port_of(authority: &str) -> Option<&str> {
    let after_host = match authority.rfind(']') {
        Some(end) => &authority[end + 1..],
        None if authority.matches(':').count() > 1 => return None, // IPv6 nue : pas de port lisible
        None => authority,
    };
    let (_, port) = after_host.rsplit_once(':')?;
    (!port.is_empty() && port.chars().all(|c| c.is_ascii_digit())).then_some(port)
}

#[cfg(test)]
mod tests {
    use super::address_candidates;

    #[test]
    fn a_bare_host_tries_https_then_http_with_the_jellyfin_ports() {
        assert_eq!(
            address_candidates("exemple.com"),
            [
                "https://exemple.com",
                "https://exemple.com:8096",
                "https://exemple.com:8920",
                "http://exemple.com",
                "http://exemple.com:8096",
            ]
        );
    }

    #[test]
    fn a_written_port_is_kept_and_both_schemes_are_tried() {
        assert_eq!(
            address_candidates(" 192.168.1.20:8096/ "),
            ["https://192.168.1.20:8096", "http://192.168.1.20:8096"]
        );
    }

    #[test]
    fn a_written_scheme_is_the_only_one_tried() {
        assert_eq!(
            address_candidates("http://salon"),
            ["http://salon", "http://salon:8096"]
        );
        assert_eq!(address_candidates("HTTPS://salon:443"), ["https://salon:443"]);
    }

    #[test]
    fn a_path_means_a_proxy_and_no_port_is_added() {
        assert_eq!(
            address_candidates("https://maison.fr/jellyfin/"),
            ["https://maison.fr/jellyfin"]
        );
        assert_eq!(
            address_candidates("maison.fr/jellyfin"),
            ["https://maison.fr/jellyfin", "http://maison.fr/jellyfin"]
        );
    }

    #[test]
    fn ipv6_with_and_without_port() {
        assert_eq!(address_candidates("http://[fd00::2]:8096"), ["http://[fd00::2]:8096"]);
        assert_eq!(
            address_candidates("http://[fd00::2]"),
            ["http://[fd00::2]", "http://[fd00::2]:8096"]
        );
    }

    #[test]
    fn what_is_not_an_address_gives_nothing() {
        assert!(address_candidates("").is_empty());
        assert!(address_candidates("   ").is_empty());
        assert!(address_candidates("ftp://salon").is_empty());
        assert!(address_candidates("mon salon").is_empty());
        assert!(address_candidates("moi@salon").is_empty());
        assert!(address_candidates("https://").is_empty());
    }
}

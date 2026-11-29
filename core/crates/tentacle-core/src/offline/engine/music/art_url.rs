//! La pochette d'un AUTRE hôte (titre hors bibliothèque) : une adresse https
//! publique, demandée SANS aucun jeton ni en-tête d'authentification — le
//! portage d'`isPublicArtUrl` (`core/musicKeep.ts`).
//!
//! Le TypeScript s'en remettait à `new URL()` (WHATWG). Le cœur n'embarque
//! pas d'analyseur d'adresses : ce qui suit refait les étapes qui décident
//! ici — identifiants, hôte, port, requête —, d'après la norme (« URL
//! Standard », état « authority » à « port », analyseur IPv4). Écart connu et
//! accepté : la conversion IDNA d'un hôte non ASCII n'est pas rejouée (un tel
//! hôte est admis s'il ne porte aucun caractère interdit).

use super::keys::utf16_len;

const MAX_ART_URL: usize = 600;
const SCHEME: &str = "https://";

/// Les « forbidden domain code points » de la norme.
fn forbidden_in_domain(character: char) -> bool {
    character <= '\u{1f}'
        || matches!(
            character,
            ' ' | '#' | '%' | '/' | ':' | '<' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '|' | '\u{7f}'
        )
}

/// Un nombre IPv4 (décimal, `0x` hexadécimal, `0` octal) ; trop grand : saturé.
fn ipv4_number(input: &str) -> Option<u64> {
    let (digits, radix) = if let Some(hex) = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")) {
        (hex, 16)
    } else if input.len() >= 2 && input.starts_with('0') {
        (&input[1..], 8)
    } else {
        (input, 10)
    };
    if input.is_empty() {
        return None;
    }
    if digits.is_empty() {
        return Some(0);
    }
    digits.chars().try_fold(0_u64, |value, character| {
        let digit = u64::from(character.to_digit(radix)?);
        Some(value.saturating_mul(u64::from(radix)).saturating_add(digit))
    })
}

/// Les étiquettes de l'hôte, sans le point final.
fn labels(host: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// « ends in a number » : l'hôte sera lu comme une adresse IPv4.
fn ends_in_number(host: &str) -> bool {
    let parts = labels(host);
    let last = parts.last().copied().unwrap_or_default();
    (!last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit())) || ipv4_number(last).is_some()
}

/// L'analyseur IPv4 de la norme : vrai si l'adresse tient.
fn valid_ipv4(host: &str) -> bool {
    let parts = labels(host);
    if parts.len() > 4 {
        return false;
    }
    let Some(numbers) = parts.iter().map(|part| ipv4_number(part)).collect::<Option<Vec<u64>>>() else {
        return false;
    };
    let Some((last, head)) = numbers.split_last() else {
        return false;
    };
    // Le dernier nombre couvre les octets que les premiers n'ont pas dits.
    let room = u32::try_from(4 - head.len()).unwrap_or(0);
    head.iter().all(|number| *number <= 255) && u128::from(*last) < 256_u128.pow(room)
}

fn hex_value(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).and_then(|digit| u8::try_from(digit).ok())
}

/// Décode les `%XX` d'un hôte (un `%` sans deux chiffres hexadécimaux reste
/// tel quel) ; ce qui ne fait pas de l'UTF-8 est refusé.
fn percent_decode(host: &str) -> Option<String> {
    let bytes = host.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        let escaped = (byte == b'%')
            .then(|| Some(hex_value(*bytes.get(index + 1)?)? * 16 + hex_value(*bytes.get(index + 2)?)?))
            .flatten();
        match escaped {
            Some(value) => {
                decoded.push(value);
                index += 3;
            }
            None => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// Un hôte de domaine (ou IPv4) que `new URL()` accepterait.
fn valid_domain(host: &str) -> bool {
    let Some(domain) = percent_decode(host).map(|decoded| decoded.to_ascii_lowercase()) else {
        return false;
    };
    if domain.is_empty() || domain.chars().any(forbidden_in_domain) {
        return false;
    }
    !ends_in_number(&domain) || valid_ipv4(&domain)
}

/// Une adresse IPv6 entre crochets : chiffres hexadécimaux, `:` et `.`.
fn valid_ipv6(inner: &str) -> bool {
    inner.contains(':')
        && inner
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b':' || byte == b'.')
}

/// Un port vide, ou des chiffres jusqu'à 65 535.
fn valid_port(port: &str) -> bool {
    port.bytes().all(|byte| byte.is_ascii_digit())
        && port.bytes().fold(0_u32, |value, byte| {
            value.saturating_mul(10).saturating_add(u32::from(byte - b'0'))
        }) <= 65_535
}

/// L'hôte et le port de l'autorité (sans les identifiants).
fn valid_host_port(host_port: &str) -> bool {
    if let Some(bracketed) = host_port.strip_prefix('[') {
        let Some((inner, after)) = bracketed.split_once(']') else {
            return false;
        };
        return valid_ipv6(inner) && (after.is_empty() || after.strip_prefix(':').is_some_and(valid_port));
    }
    let (host, port) = host_port.split_once(':').unwrap_or((host_port, ""));
    valid_domain(host) && valid_port(port)
}

/// `[?&](api_key|apikey|token)=`, sans casse, dans la requête.
fn query_carries_secret(query: &str) -> bool {
    let search = format!("?{}", query.to_ascii_lowercase());
    ["?", "&"].iter().any(|lead| {
        ["api_key=", "apikey=", "token="]
            .iter()
            .any(|name| search.contains(&format!("{lead}{name}")))
    })
}

/// Une adresse https publique, sans identifiants ni jeton dans la requête.
pub fn is_public_art_url(url: &str) -> bool {
    if utf16_len(url) > MAX_ART_URL || !url.starts_with(SCHEME) {
        return false;
    }
    // La norme retire toute tabulation et tout saut de ligne, puis les blancs des bords.
    let cleaned: String = url.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
    let cleaned = cleaned.trim_end_matches(|c: char| c <= ' ');
    let rest = cleaned[SCHEME.len()..].trim_start_matches(['/', '\\']);
    let authority_end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);
    let host_port = match authority.rsplit_once('@') {
        // Identifiants : seuls `@` et `:@` laissent nom et mot de passe vides.
        Some((userinfo, host_port)) if userinfo.is_empty() || userinfo == ":" => host_port,
        Some(_) => return false,
        None => authority,
    };
    if !valid_host_port(host_port) {
        return false;
    }
    let before_fragment = tail.split('#').next().unwrap_or_default();
    let query = before_fragment
        .split_once('?')
        .map(|(_, query)| query)
        .unwrap_or_default();
    !query_carries_secret(query)
}

/// Une pochette de CE Jellyfin (session directe) : `<base>/Items/<id>/Images/…`,
/// sans jeton ni identifiant (Jellyfin n'en demande pas pour une image).
pub fn is_session_jellyfin_art(url: &str, base_url: &str) -> bool {
    let base = base_url.trim_end_matches('/');
    let Some(rest) = url.strip_prefix(base).and_then(|rest| rest.strip_prefix("/Items/")) else {
        return false;
    };
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    !base.is_empty()
        && utf16_len(url) <= MAX_ART_URL
        && path.contains("/Images/")
        && !path.contains("//")
        && path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-'))
        && query
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'=' | b'&' | b'%'))
        && !query_carries_secret(query)
}

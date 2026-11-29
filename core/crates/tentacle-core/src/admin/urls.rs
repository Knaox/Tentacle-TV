//! Les adresses telles que l'administration les juge (`hostOf`, `isHttpUrl` de
//! `serviceSummary.ts`) : l'hôte à afficher, et ce que le serveur accepte pour Jellyfin.

/// L'hôte d'une adresse (port compris), ou la chaîne telle quelle (`hostOf`).
pub fn host_of(url: &str) -> String {
    let trimmed = url.trim();
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return trimmed.to_owned();
    };
    if scheme.is_empty() || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)) {
        return trimmed.to_owned();
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or(authority).to_ascii_lowercase();
    // Le port par défaut ne se dit pas (`new URL().host`).
    let default = match scheme.to_ascii_lowercase().as_str() {
        "http" => Some(":80"),
        "https" => Some(":443"),
        _ => None,
    };
    match default {
        Some(port) if host.ends_with(port) => host.trim_end_matches(port).to_owned(),
        _ => host,
    }
}

/// Une adresse absolue en http(s) — ce que le serveur accepte pour Jellyfin (`isHttpUrl`).
pub fn is_http_url(value: &str) -> bool {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    let rest = if lower.starts_with("http://") {
        &value[7..]
    } else if lower.starts_with("https://") {
        &value[8..]
    } else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    let host = if host.starts_with('[') {
        host
    } else {
        host.split(':').next().unwrap_or("")
    };
    !host.is_empty() && !host.contains(char::is_whitespace)
}

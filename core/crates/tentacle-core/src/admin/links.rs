//! Le verdict des liens du serveur — portage de
//! `packages/shared/src/serverLinks/serverLinksVerdict.ts` (parité :
//! `core/parity/admin/serverLinks.cases.json`). Lu par la vue d'ensemble ET
//! par l'assistant : ce qui est fait, ce qui reste, et pourquoi une adresse
//! renseignée ne suffit pas. Une sonde qui échoue dit « à vérifier », jamais
//! « cassé ».
//!
//! ⚠️ L'hôte d'une adresse est lu ici sans le `URL` de WHATWG (pas de crate
//! `url` dans le module web : elle pèse ses tables IDNA) : les formes
//! exotiques (IPv4 en hexadécimal, noms internationaux) peuvent se classer
//! autrement que dans le TypeScript. Les cas communs n'en portent pas.

use super::attention::{LinkCheck, LinkEndpoint};
pub use super::links_types::*;

impl LinkCheckVerdict {
    /// Ce que le modèle d'attention en lit.
    pub fn as_check(&self) -> LinkCheck {
        LinkCheck {
            id: self.id.to_owned(),
            state: self.state.to_owned(),
            endpoints: self
                .endpoints
                .iter()
                .map(|e| LinkEndpoint {
                    role: e.role.to_owned(),
                    issues: e.issues.iter().map(|i| (*i).to_owned()).collect(),
                })
                .collect(),
        }
    }
}

const PRIVATE_SUFFIXES: [&str; 6] = [".local", ".lan", ".home", ".internal", ".home.arpa", ".localdomain"];

fn private_ipv4(host: &str) -> bool {
    let parts: Vec<Option<u32>> = host.split('.').map(|p| p.parse().ok()).collect();
    let [Some(a), Some(b), Some(_), Some(_)] = parts[..] else {
        return false;
    };
    if parts.iter().flatten().any(|p| *p > 255) {
        return false;
    }
    a == 10
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 169 && b == 254)
        || (a == 100 && (64..=127).contains(&b))
}

/// L'hôte d'une adresse http(s), en minuscules, sans crochets ; `None` : invalide.
fn host_of(url: &str) -> Option<String> {
    let url = crate::text::js_trim(url);
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or("");
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        (host, after.strip_prefix(':').unwrap_or(after))
    } else {
        authority.split_once(':').unwrap_or((authority, ""))
    };
    if !port.bytes().all(|b| b.is_ascii_digit()) || host.chars().any(|c| c.is_whitespace() || c == '%') {
        return None;
    }
    Some(host.to_lowercase())
}

/// Où mène une adresse : `loopback`, `private`, `internal-name`, `public`, `invalid`.
pub fn link_host_kind(url: &str) -> &'static str {
    let Some(host) = host_of(url) else { return "invalid" };
    if host.is_empty() {
        return "invalid";
    }
    let loopback = host == "localhost" || host.ends_with(".localhost") || host == "::1" || host.starts_with("127.");
    if loopback || host == "0.0.0.0" {
        return "loopback";
    }
    let dotted = host.split('.').count() == 4
        && host
            .split('.')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    if dotted {
        // Le `URL` de WHATWG refuse une adresse IPv4 dont un nombre dépasse 255.
        if host.split('.').any(|p| !p.parse::<u32>().is_ok_and(|n| n <= 255)) {
            return "invalid";
        }
        return if private_ipv4(&host) { "private" } else { "public" };
    }
    if host.contains(':') {
        let private = ["fc", "fd", "fe80"].iter().any(|prefix| host.starts_with(prefix));
        return if private { "private" } else { "public" };
    }
    if !host.contains('.') {
        return "internal-name";
    }
    if PRIVATE_SUFFIXES.iter().any(|suffix| host.ends_with(suffix)) {
        "private"
    } else {
        "public"
    }
}

fn is_https(url: &str) -> bool {
    crate::text::js_trim(url).to_lowercase().starts_with("https://")
}

fn probe_issues(probe: Option<&LinkProbe>) -> Vec<&'static str> {
    match probe.map(|p| p.result.as_str()) {
        Some("other-server") => vec!["other-server"],
        Some("unexpected") => vec!["unexpected"],
        Some("http-error") => vec!["http-error"],
        Some("unreachable" | "timeout") => vec!["unverified"],
        _ => Vec::new(),
    }
}

fn endpoint(
    role: &'static str,
    url: Option<&String>,
    probe: Option<&LinkProbe>,
    issues: Vec<&'static str>,
) -> LinkEndpointVerdict {
    let mut all = issues;
    all.extend(probe_issues(probe));
    let filled = url.is_some_and(|u| !u.is_empty());
    let tone = if !filled {
        "neutral"
    } else if !all.is_empty() {
        "warning"
    } else if probe.is_some_and(|p| p.result == "ok") {
        "success"
    } else {
        "neutral"
    };
    LinkEndpointVerdict {
        role,
        url: url.cloned(),
        probe: probe.cloned(),
        tone,
        issues: all,
    }
}

fn public_issues(url: &str, needs_https: bool) -> Vec<&'static str> {
    let mut issues = Vec::new();
    match link_host_kind(url) {
        "loopback" | "internal-name" => issues.push("internal-host"),
        "private" => issues.push("not-public"),
        _ => {}
    }
    if needs_https && !is_https(url) {
        issues.push("not-https");
    }
    issues
}

fn state_of(endpoints: &[LinkEndpointVerdict]) -> &'static str {
    let filled: Vec<&LinkEndpointVerdict> = endpoints
        .iter()
        .filter(|e| e.url.as_deref().is_some_and(|u| !u.is_empty()))
        .collect();
    if filled.iter().any(|e| !e.issues.is_empty()) {
        "attention"
    } else if filled.iter().any(|e| e.probe.is_none()) {
        "unknown"
    } else {
        "done"
    }
}

fn some(url: &Option<String>) -> Option<&String> {
    url.as_ref().filter(|u| !u.is_empty())
}

fn public_url_check(report: &ServerLinksReport) -> LinkCheckVerdict {
    let tentacle = &report.tentacle;
    let notes = if tentacle.source.as_deref() == Some("env") {
        vec!["from-env"]
    } else {
        Vec::new()
    };
    let Some(url) = some(&tentacle.url) else {
        return LinkCheckVerdict {
            id: "publicUrl",
            state: "todo",
            endpoints: vec![endpoint("tentacle", None, None, Vec::new())],
            notes,
        };
    };
    let verdict = endpoint("tentacle", Some(url), tentacle.probe.as_ref(), public_issues(url, true));
    LinkCheckVerdict {
        id: "publicUrl",
        state: state_of(std::slice::from_ref(&verdict)),
        endpoints: vec![verdict],
        notes,
    }
}

fn direct_play_check(report: &ServerLinksReport) -> LinkCheckVerdict {
    let direct = &report.direct;
    let public = some(&direct.public_url);
    let private = some(&direct.private_url);
    let mut public_side = public.map(|url| public_issues(url, false)).unwrap_or_default();
    // Un navigateur sur la page https:// de Tentacle refuse un flux en http://.
    if let (Some(url), Some(page)) = (public, some(&report.tentacle.url))
        && is_https(page)
        && !is_https(url)
    {
        public_side.push("mixed-content");
    }
    if public.is_some()
        && direct
            .public_probe
            .as_ref()
            .is_some_and(|p| p.result == "ok" && p.cors == Some(false))
    {
        public_side.push("cors-missing");
    }
    let private_side = match private.map(|url| link_host_kind(url)) {
        Some("loopback" | "internal-name") => vec!["internal-host"],
        _ => Vec::new(),
    };
    let endpoints = vec![
        endpoint(
            "jellyfinPublic",
            direct.public_url.as_ref(),
            direct.public_probe.as_ref(),
            public_side,
        ),
        endpoint(
            "jellyfinPrivate",
            direct.private_url.as_ref(),
            direct.private_probe.as_ref(),
            private_side,
        ),
    ];
    // L'adresse privée suffit (réseau local) ; la publique n'est jugée que si elle est réglée.
    if !direct.enabled || private.is_none() {
        return LinkCheckVerdict {
            id: "directPlay",
            state: "todo",
            endpoints,
            notes: vec!["direct-disabled"],
        };
    }
    let notes = if report.legacy_clients_relayed == Some(true) {
        vec!["legacy-relayed"]
    } else {
        Vec::new()
    };
    LinkCheckVerdict {
        id: "directPlay",
        state: state_of(&endpoints),
        endpoints,
        notes,
    }
}

pub fn evaluate_server_links(report: &ServerLinksReport) -> Vec<LinkCheckVerdict> {
    vec![public_url_check(report), direct_play_check(report)]
}

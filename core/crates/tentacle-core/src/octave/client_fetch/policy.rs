//! La RÈGLE des requêtes déléguées — le port de `plugins/pluginClientFetch.ts`
//! (miroir du serveur et des extensions) : une extension DÉCRIT une requête HTTP,
//! l'appareil l'exécute depuis SA connexion, à la condition qu'elle tienne dans
//! ce que l'extension a DÉCLARÉ (`runtime.clientFetch`). Le cœur ne nomme
//! aucune source et ne devient jamais un relais ouvert : https seul, hôtes
//! déclarés (noms exacts), ni identifiants ni port, en-têtes de connexion et
//! d'authentification interdits, corps et délais bornés.
//!
//! L'analyse d'une adresse suit la norme WHATWG (`url`, la même que le `URL`
//! de JavaScript : hôte en minuscules, IDNA, tabulations retirées).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::octave::js;

/// Les bornes (`CLIENT_FETCH_LIMITS`).
pub const MAX_HOSTS: usize = 16;
pub const MAX_HEADERS: usize = 20;
pub const MAX_HEADER_BYTES: usize = 8 * 1024;
pub const MAX_REQUEST_BODY: usize = 64 * 1024;
pub const DEFAULT_TIMEOUT_MS: u32 = 5_000;
pub const MAX_TIMEOUT_MS: u32 = 8_000;
pub const DEFAULT_MAX_BYTES: usize = 1024 * 1024;
pub const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_REDIRECTS: usize = 3;
pub const MAX_PARALLEL: usize = 4;
pub const PER_MINUTE: usize = 30;
pub const PER_HOUR: usize = 300;

/// `runtime.clientFetch`, validé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientFetchManifest {
    /// Les hôtes que l'appareil joint pour l'extension (noms exacts).
    pub hosts: Vec<String>,
    /// Les hôtes dont l'appareil lit un flux EN DIRECT ; un joker en tête permis.
    pub media_hosts: Vec<String>,
}

/// Une requête, telle que l'extension la décrit — validée par `check_request`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientFetchRequest {
    pub post: bool,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    pub timeout_ms: u32,
    pub max_bytes: usize,
}

const FORBIDDEN_EXACT: [&str; 17] = [
    "cookie",
    "cookie2",
    "authorization",
    "host",
    "connection",
    "keep-alive",
    "content-length",
    "transfer-encoding",
    "te",
    "trailer",
    "upgrade",
    "expect",
    "forwarded",
    "x-real-ip",
    "via",
    "x-forwarded-for",
    "x-forwarded-host",
];
const FORBIDDEN_PREFIXES: [&str; 6] = [
    "proxy-",
    "sec-",
    "x-tentacle-",
    "x-emby-",
    "x-mediabrowser-",
    "x-forwarded-",
];

/// Jamais posés par l'extension : connexion, authentification, empreinte du navigateur.
fn forbidden_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    FORBIDDEN_EXACT.contains(&lower.as_str()) || FORBIDDEN_PREFIXES.iter().any(|prefix| lower.starts_with(prefix))
}

/// `^[A-Za-z0-9!#$%&'*+.^_`|~-]{1,64}$`.
fn header_name_ok(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+.^_`|~-".contains(&byte))
}

/// `^(?!-)[a-z0-9-]{1,63}(?<!-)$`.
fn label_ok(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

const LOCAL_SUFFIXES: [&str; 8] = [
    "localhost",
    "local",
    "internal",
    "lan",
    "home",
    "arpa",
    "test",
    "invalid",
];

/// Un nom d'hôte PUBLIC et déclarable : au moins deux labels, ni IP, ni `localhost`, ni domaine local.
pub fn is_declarable_host(host: &str) -> bool {
    if host.len() > 253 || host != host.to_lowercase() {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || !labels.iter().all(|label| label_ok(label)) {
        return false;
    }
    if labels
        .last()
        .is_some_and(|last| last.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return false;
    }
    !LOCAL_SUFFIXES
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

fn host_list(value: Option<&Value>, wildcard: bool) -> Option<Vec<String>> {
    let Some(value) = value else { return Some(Vec::new()) };
    let list = value.as_array().filter(|list| list.len() <= MAX_HOSTS)?;
    let mut out: Vec<String> = Vec::new();
    for entry in list {
        let text = entry.as_str()?;
        let bare = if wildcard {
            text.strip_prefix("*.").unwrap_or(text)
        } else {
            text
        };
        if !is_declarable_host(bare) {
            return None;
        }
        if !out.iter().any(|known| known == text) {
            out.push(text.to_owned());
        }
    }
    Some(out)
}

/// `runtime.clientFetch` validé ; `None` absent ou mal formé (aucun hôte, ou un hôte refusé).
pub fn read_manifest(raw: &Value) -> Option<ClientFetchManifest> {
    let fields = raw.as_object()?;
    let hosts = host_list(fields.get("hosts"), false)?;
    let media_hosts = host_list(fields.get("mediaHosts"), true)?;
    (!hosts.is_empty()).then_some(ClientFetchManifest { hosts, media_hosts })
}

/// `host` est-il dans `patterns` ? Égalité exacte ; `*.d` vaut tout sous-domaine de `d` (jamais `d` lui-même).
pub fn host_allowed(host: &str, patterns: &[String]) -> bool {
    let host = host.to_lowercase();
    patterns.iter().any(|pattern| match pattern.strip_prefix("*.") {
        Some(domain) => host.ends_with(&format!(".{domain}")) && host.len() > domain.len() + 1,
        None => host == *pattern,
    })
}

/// Une adresse https sans identifiants ni port, d'un hôte de `patterns`.
pub fn allowed_url(raw: &str, patterns: &[String]) -> Option<Url> {
    let url = Url::parse(raw).ok()?;
    let clean =
        url.scheme() == "https" && url.username().is_empty() && url.password().is_none() && url.port().is_none();
    let host = url.host_str()?.to_owned();
    (clean && host_allowed(&host, patterns)).then_some(url)
}

/// `Number.isInteger(n) && n > 0 && n <= max` (un `5000.0` est un entier, comme en JavaScript).
fn whole_number(value: Option<&Value>, max: u64, refusal: &str) -> Result<Option<u64>, String> {
    match value {
        None => Ok(None),
        Some(value) => value
            .as_f64()
            .filter(|number| number.fract() == 0.0 && *number > 0.0 && *number <= max as f64)
            .map(|number| Some(number as u64))
            .ok_or_else(|| refusal.to_owned()),
    }
}

/// La requête est-elle permise par ce manifeste ? Le motif sert au journal, jamais affiché ;
/// il est celui de `checkClientFetchRequest`, mot pour mot (cas communs).
pub fn check_request(raw: &Value, manifest: &ClientFetchManifest) -> Result<ClientFetchRequest, String> {
    let refused = |reason: &str| Err(reason.to_owned());
    // Un tableau est un objet pour JavaScript : il n'a simplement pas de méthode.
    let empty = serde_json::Map::new();
    let fields = match raw {
        Value::Object(fields) => fields,
        Value::Array(_) => &empty,
        _ => return refused("requête absente"),
    };
    let post = match fields.get("method").and_then(Value::as_str) {
        Some("GET") => false,
        Some("POST") => true,
        _ => return refused("méthode refusée"),
    };
    let url = match fields.get("url").and_then(Value::as_str) {
        Some(url) if js::utf16_len(url) <= 4096 && allowed_url(url, &manifest.hosts).is_some() => url,
        _ => return refused("adresse hors des hôtes déclarés"),
    };
    let body = match fields.get("body") {
        None => None,
        Some(Value::String(body)) if post && body.len() <= MAX_REQUEST_BODY => Some(body.clone()),
        Some(_) => return refused("corps refusé"),
    };
    let timeout = whole_number(fields.get("timeoutMs"), u64::from(MAX_TIMEOUT_MS), "délai refusé")?;
    let max_bytes = whole_number(fields.get("maxBytes"), MAX_RESPONSE_BYTES as u64, "taille refusée")?;
    let kind = fields.get("kind");
    if kind.is_some_and(|kind| kind.as_str() != Some("play") && kind.as_str() != Some("prefetch")) {
        return refused("nature refusée");
    }
    match fields.get("burst") {
        None | Some(Value::Bool(false)) => {}
        Some(Value::Bool(true)) if kind.and_then(Value::as_str) == Some("prefetch") => {}
        Some(_) => return refused("rafale refusée"),
    }
    let headers = match fields.get("headers") {
        None => Vec::new(),
        Some(raw_headers) => checked_headers(raw_headers)?,
    };
    Ok(ClientFetchRequest {
        post,
        url: url.to_owned(),
        headers,
        body,
        timeout_ms: timeout.map_or(DEFAULT_TIMEOUT_MS, |ms| ms as u32),
        max_bytes: max_bytes.map_or(DEFAULT_MAX_BYTES, |bytes| bytes as usize),
    })
}

/// Les en-têtes de l'extension : un objet, 20 au plus, noms permis, valeurs d'une ligne, 8 Kio en tout.
fn checked_headers(raw: &Value) -> Result<Vec<(String, String)>, String> {
    let entries = raw.as_object().ok_or("en-têtes refusés")?;
    if entries.len() > MAX_HEADERS {
        return Err("trop d'en-têtes".to_owned());
    }
    let mut headers = Vec::new();
    let mut bytes = 0;
    for (name, value) in entries {
        if !header_name_ok(name) || forbidden_header(name) {
            return Err(format!("en-tête interdit : {}", js::utf16_prefix(name, 64)));
        }
        let value = match value.as_str() {
            Some(value) if !value.contains(['\r', '\n', '\0']) => value,
            _ => return Err("valeur d'en-tête refusée".to_owned()),
        };
        // `name.length` : un nom permis n'a que des caractères ASCII (un octet, une unité).
        bytes += name.len() + value.len();
        headers.push((name.clone(), value.to_owned()));
    }
    if bytes > MAX_HEADER_BYTES {
        return Err("en-têtes trop longs".to_owned());
    }
    Ok(headers)
}

//! LA BORNE des vues — pendant exact de `viewPath.ts` : toute requête qu'une
//! vue fait partir reste sous `/api/plugins/<id>/`. Chemins relatifs et sûrs,
//! gabarits remplis par segments ENTIERS (jamais `.` ni `..`), le reste des
//! paramètres en requête triée. C'est le trou du pont `postMessage`, fermé.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::read::is_key;
use crate::extensions::text::{form_query, plugin_route, safe_path, utf16_len};
use crate::text::{encode_uri_component, is_js_whitespace};

/// Un chemin de route de l'extension : `^\/[A-Za-z0-9_\-/]{1,100}$`, sans `//`.
pub fn read_view_path(value: Option<&Value>) -> Option<String> {
    safe_path(value).map(str::to_owned)
}

fn is_literal(segment: &str) -> bool {
    (1..=100).contains(&segment.len())
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// `{clé}` → `clé`.
fn placeholder(segment: &str) -> Option<&str> {
    segment.strip_prefix('{')?.strip_suffix('}').filter(|key| is_key(key))
}

/// Un gabarit de chemin : des segments littéraux ou `{clé}`, 200 unités au plus.
pub fn read_path_template(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let rest = text.strip_prefix('/')?;
    let ok = utf16_len(text) <= 200
        && rest
            .split('/')
            .all(|segment| is_literal(segment) || placeholder(segment).is_some());
    ok.then(|| text.to_owned())
}

/// Les clés que réclame un gabarit, dans l'ordre.
pub fn template_keys(template: &str) -> Vec<String> {
    template
        .get(1..)
        .unwrap_or_default()
        .split('/')
        .filter_map(placeholder)
        .map(str::to_owned)
        .collect()
}

/// Une valeur de segment : `[A-Za-z0-9_.:-]{1,200}`, jamais `.` ni `..`.
fn fillable(value: &str) -> bool {
    (1..=200).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':' | b'-'))
        && value != "."
        && value != ".."
}

/// Le gabarit rempli, ou rien s'il manque une valeur ou qu'une valeur ne remplit pas un segment sûr.
pub fn fill_path_template(template: &str, params: &BTreeMap<String, String>) -> Option<String> {
    let mut segments = Vec::new();
    for segment in template.get(1..).unwrap_or_default().split('/') {
        match placeholder(segment) {
            None => segments.push(segment.to_owned()),
            Some(key) => {
                let value = params.get(key).filter(|value| fillable(value))?;
                segments.push(encode_uri_component(value));
            }
        }
    }
    Some(format!("/{}", segments.join("/")))
}

/// `new URLSearchParams(paires triées).toString()`.
pub fn view_query(params: &BTreeMap<String, String>) -> String {
    let pairs: Vec<(&str, &str)> = params
        .iter()
        .filter(|(key, _)| is_key(key))
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    form_query(&pairs)
}

/// La racine d'une extension : `/api/plugins/<id>`.
pub fn plugin_root(plugin_id: &str) -> String {
    plugin_route(plugin_id, "")
}

/// L'adresse (relative au serveur) d'une requête de vue, ou rien si elle sortait de sa borne.
pub fn view_request_url(plugin_id: &str, template: &str, params: &BTreeMap<String, String>) -> Option<String> {
    read_path_template(Some(&Value::String(template.to_owned())))?;
    let path = fill_path_template(template, params)?;
    let used: BTreeSet<String> = template_keys(template).into_iter().collect();
    let rest: BTreeMap<String, String> = params
        .iter()
        .filter(|(key, _)| !used.contains(*key))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let query = view_query(&rest);
    let separator = if query.is_empty() { "" } else { "?" };
    Some(format!("{}{path}{separator}{query}", plugin_root(plugin_id)))
}

/// Une requête de vue reste-t-elle sous la racine de SON extension ? (La garde du serveur.)
pub fn is_under_plugin_root(plugin_id: &str, url: &str) -> bool {
    let root = format!("{}/", plugin_root(plugin_id));
    let path = url.split('?').next().unwrap_or_default();
    let Some(rest) = path.strip_prefix(&root) else {
        return false;
    };
    rest.split('/').all(|segment| {
        let lower = segment.to_ascii_lowercase();
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && !lower.contains("%2e")
            && !lower.contains("%2f")
            && !lower.contains("%5c")
            && !segment.contains('\\')
    })
}

/// Le reste d'une adresse après l'hôte : `(\/[^\s"'<>\\^`{|}]{0,400})?`.
fn safe_url_rest(rest: &str) -> bool {
    rest.is_empty()
        || (rest.starts_with('/')
            && utf16_len(rest) <= 401
            && !rest.chars().any(|c| {
                is_js_whitespace(c) || matches!(c, '"' | '\'' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}')
            }))
}

fn is_host_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')
}

/// `https://<hôte>` puis le reste : l'hôte (`[A-Za-z0-9.-]{1,100}`) et le reste, ou rien.
fn split_host(url: &str, scheme: &str) -> Option<(String, String)> {
    let after = url.strip_prefix(scheme)?;
    let end = after
        .find(|c: char| !c.is_ascii() || !is_host_char(c as u8))
        .unwrap_or(after.len());
    let (host, rest) = after.split_at(end);
    (1..=100)
        .contains(&host.len())
        .then(|| (host.to_owned(), rest.to_owned()))
}

/// Un segment de point, en clair ou encodé (`%2e` : un analyseur d'adresse le lit comme `.`).
const DOT_SEGMENTS: &[&str] = &[".", "..", "%2e", ".%2e", "%2e.", "%2e%2e"];

/// Un segment d'image sûr : non vide, jamais un point de remontée, ni un séparateur encodé,
/// `%` toujours suivi de deux chiffres hexadécimaux.
fn safe_image_segment(segment: &str) -> bool {
    let lower = segment.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let percent_ok = bytes.iter().enumerate().all(|(index, byte)| {
        *byte != b'%'
            || (bytes.get(index + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(index + 2).is_some_and(u8::is_ascii_hexdigit))
    });
    !segment.is_empty()
        && !DOT_SEGMENTS.contains(&lower.as_str())
        && !lower.contains("%2f")
        && !lower.contains("%5c")
        && percent_ok
}

fn is_image_mark(byte: u8) -> bool {
    matches!(
        byte,
        b'_' | b'-' | b'.' | b'%' | b'~' | b'!' | b'\'' | b'(' | b')' | b'*'
    )
}

/// Une image : chemin de l'extension (avec le jeton), ou `https://` d'un hôte déclaré.
pub fn read_image_source(value: Option<&Value>, plugin_id: &str, image_hosts: &[String]) -> Option<(String, bool)> {
    let text = value?.as_str()?;
    if text.starts_with('/') {
        let (path, query) = text
            .split_once('?')
            .map_or((text, None), |(path, query)| (path, Some(query)));
        let path_ok = (2..=301).contains(&path.len())
            && path[1..]
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'/' || is_image_mark(byte))
            && path[1..].split('/').all(safe_image_segment);
        let query_ok = query.is_none_or(|query| {
            (1..=200).contains(&query.len())
                && query.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'=' | b'&' | b'+') || is_image_mark(byte)
                })
        });
        return (path_ok && query_ok).then(|| (format!("{}{text}", plugin_root(plugin_id)), true));
    }
    let (host, rest) = split_host(text, "https://")?;
    let listed = image_hosts.iter().any(|allowed| *allowed == host.to_ascii_lowercase());
    (listed && safe_url_rest(&rest)).then(|| (text.to_owned(), false))
}

/// Une adresse ouverte dans le navigateur du système : `http(s)://hôte[:port][/reste]`.
pub fn read_external_url(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let (_, rest) = split_host(text, "https://").or_else(|| split_host(text, "http://"))?;
    let rest = match rest.strip_prefix(':') {
        Some(after) => {
            let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
            if !(1..=5).contains(&digits) {
                return None;
            }
            after[digits..].to_owned()
        }
        None => rest,
    };
    safe_url_rest(&rest).then(|| text.to_owned())
}

/// Un hôte d'images du manifeste : minuscules, au moins un point, étiquettes de 1 à 63, sans joker.
pub fn read_image_host(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    let label_ok = |label: &str| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    let ok = utf16_len(text) <= 100 && text.split('.').count() >= 2 && text.split('.').all(label_ok);
    ok.then(|| text.to_owned())
}

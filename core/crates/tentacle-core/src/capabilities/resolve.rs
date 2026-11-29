//! Ce qu'un serveur sait faire, décidé UNE fois d'après sa déclaration.
//!
//! Règle pure, sans horloge ni réseau. Chaque fonction est le pendant exact
//! de celle de `serverCapabilities.ts`, dans le même ordre.

use serde_json::Value;

use super::table::SERVER_CAPABILITIES;
use crate::text::{js_parse_int_or_zero, js_trim};

/// Une clé connue de CE cœur ?
pub fn is_server_capability(value: &Value) -> bool {
    value.as_str().is_some_and(|key| known_key(key).is_some())
}

/// `key` est-elle une capacité de la liste fermée ?
pub(crate) fn is_known_capability(key: &str) -> bool {
    known_key(key).is_some()
}

/// La clé telle que la table la porte (durée `'static`), si elle existe.
fn known_key(key: &str) -> Option<&'static str> {
    SERVER_CAPABILITIES
        .iter()
        .map(|(known, _)| *known)
        .find(|known| *known == key)
}

/// « 1.22.3 » → [1, 22, 3] ; un segment illisible ou absent vaut 0. Le « v »
/// de tête et tout ce qui suit le troisième segment sont ignorés
/// (« 1.40.0+preview.abc » vaut 1.40.0).
fn version_parts(version: &str) -> [i64; 3] {
    let trimmed = js_trim(version);
    let bare = trimmed.strip_prefix(['v', 'V']).unwrap_or(trimmed);
    let mut parts = [0_i64; 3];
    for (slot, part) in parts.iter_mut().zip(bare.split(['.', '+', '-'])) {
        *slot = js_parse_int_or_zero(part);
    }
    parts
}

/// `version` atteint-elle `since` ?
fn reaches(version: &str, since: &str) -> bool {
    version_parts(version) >= version_parts(since)
}

/// Ce qu'un serveur de CETTE version déclare : les clés dont `since` est
/// atteint par sa version, dans l'ordre du contrat.
pub fn server_capabilities_at(version: &str) -> Vec<&'static str> {
    SERVER_CAPABILITIES
        .iter()
        .filter(|(_, since)| reaches(version, since))
        .map(|(key, _)| *key)
        .collect()
}

/// Les capacités d'un serveur d'après son `GET /api/config` :
/// - il déclare `capabilities` → sa liste, réduite aux clés connues, sans
///   doublon, dans SON ordre ;
/// - il ne déclare rien (serveur d'avant) → les clés dont `since` est atteint
///   par sa version ;
/// - pas de réponse, réponse illisible → aucune. Rien n'est deviné.
pub fn resolve_server_capabilities(source: &Value) -> Vec<&'static str> {
    let Some(fields) = source.as_object() else {
        return Vec::new();
    };
    if let Some(declared) = fields.get("capabilities").and_then(Value::as_array) {
        let mut keys: Vec<&'static str> = Vec::new();
        for key in declared.iter().filter_map(Value::as_str).filter_map(known_key) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        return keys;
    }
    match fields.get("version").and_then(Value::as_str) {
        Some(version) if !version.is_empty() => server_capabilities_at(version),
        _ => Vec::new(),
    }
}

/// Les clés que CE cœur connaît et que le serveur ne déclare pas.
pub fn missing_server_capabilities(capabilities: &[&str]) -> Vec<&'static str> {
    SERVER_CAPABILITIES
        .iter()
        .map(|(key, _)| *key)
        .filter(|key| !capabilities.contains(key))
        .collect()
}

/// La version de serveur la plus récente qu'exige une capacité manquante ;
/// `None` si rien ne manque.
pub fn newest_missing_since(capabilities: &[&str]) -> Option<&'static str> {
    let mut newest: Option<&'static str> = None;
    for (key, since) in SERVER_CAPABILITIES {
        if capabilities.contains(key) {
            continue;
        }
        if newest.is_none_or(|current| !reaches(current, since)) {
            newest = Some(since);
        }
    }
    newest
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;

    #[test]
    fn declared_list_wins_reduced_to_known_keys() {
        let source = json!({ "version": "9.9.9", "capabilities": ["admin.remoteAccess", "future.thing", 42] });
        assert_eq!(resolve_server_capabilities(&source), vec!["admin.remoteAccess"]);
    }

    #[test]
    fn unreadable_source_has_no_capability() {
        for source in [json!(null), json!({}), json!({ "version": 3 }), json!("x"), json!([])] {
            assert!(resolve_server_capabilities(&source).is_empty());
        }
    }

    #[test]
    fn preview_build_counts_as_its_base_version() {
        assert_eq!(version_parts("v1.40.0+preview.abc12345"), [1, 40, 0]);
        assert!(reaches("1.40.0+preview.abc", "1.40.0"));
        assert!(!reaches("1.39.9", "1.40.0"));
    }

    /// Un cas commun : l'entrée et ce que le TypeScript en rend.
    #[derive(Deserialize)]
    struct Expected {
        resolved: Vec<String>,
        missing: Vec<String>,
        #[serde(rename = "newestMissingSince")]
        newest_missing_since: Option<String>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Value, Expected>("capabilities/resolve.cases.json");
        assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
        for case in cases {
            let resolved = resolve_server_capabilities(&case.input);
            assert_eq!(resolved, case.expected.resolved, "resolved — {}", case.name);
            assert_eq!(
                missing_server_capabilities(&resolved),
                case.expected.missing,
                "missing — {}",
                case.name
            );
            assert_eq!(
                newest_missing_since(&resolved).map(str::to_owned),
                case.expected.newest_missing_since,
                "newestMissingSince — {}",
                case.name
            );
        }
    }
}

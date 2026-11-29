//! La recherche HORS bibliothèque, telle que les extensions la proposent — le
//! contrat `search` (`packages/shared/src/search/pluginSearch.ts`), à
//! l'identique : les SOURCES (les plugins actifs et configurés qui savent
//! chercher) et les adresses de leurs routes.
//!
//! Le cœur ne sait RIEN de ce que l'extension cherche ni d'où elle le tient.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::text::{field, plugin_url, safe_path};
use super::titles::{declared, plugin_id};
use crate::text::{is_js_whitespace, js_trim};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtSearchKind")]
pub enum ExternalKind {
    Movie,
    Series,
}

impl ExternalKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchProvider")]
pub struct SearchProvider {
    pub plugin_id: String,
    pub path: String,
    /// Route de la filmographie hors bibliothèque (`search.person`), sinon `null`.
    pub person_path: Option<String>,
    /// Route des volets d'une saga hors bibliothèque (`search.collection`) ; absente sinon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub collection_path: Option<String>,
    pub types: Option<Vec<ExternalKind>>,
    /// Le nom de la section : celui du manifeste, dans la langue de l'interface.
    pub label: String,
    /// Le nom court du plugin, pour dire d'où viennent les résultats.
    pub source: String,
}

/// « Nom — sous-titre » se présente comme « Nom » : ce qui précède le premier
/// tiret entouré de deux blancs (`/\s[—–-]\s/`), rogné ; vide, le nom entier.
pub fn short_plugin_name(name: &str) -> String {
    let chars: Vec<(usize, char)> = name.char_indices().collect();
    let cut = chars.windows(3).find_map(|window| {
        let dash = matches!(window[1].1, '—' | '–' | '-');
        (is_js_whitespace(window[0].1) && dash && is_js_whitespace(window[2].1)).then_some(window[0].0)
    });
    let head = js_trim(&name[..cut.unwrap_or(name.len())]);
    if head.is_empty() {
        name.to_owned()
    } else {
        head.to_owned()
    }
}

/// Le nom de la section : `labels[lang]`, sinon `labels.en`, sinon le repli.
/// (Le serveur ne relaie que des textes : toute autre valeur est ignorée.)
fn section_label(search: &Value, lang: &str, fallback: &str) -> String {
    let labels = field(search, "labels");
    let named = |key: &str| labels.and_then(|labels| field(labels, key)).and_then(Value::as_str);
    named(lang).or_else(|| named("en")).unwrap_or(fallback).to_owned()
}

/// Les plugins actifs, configurés, qui savent chercher.
pub fn search_providers(plugins: &[Value], lang: &str, fallback_label: &str) -> Vec<SearchProvider> {
    plugins
        .iter()
        .filter_map(|plugin| {
            let search = declared(plugin, "search")?;
            let path = safe_path(field(search, "path"))?;
            let types: Vec<ExternalKind> = field(search, "types")
                .and_then(Value::as_array)
                .map(|types| {
                    types
                        .iter()
                        .filter_map(|kind| serde_json::from_value(kind.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            Some(SearchProvider {
                plugin_id: plugin_id(plugin)?.to_owned(),
                path: path.to_owned(),
                person_path: safe_path(field(search, "person")).map(str::to_owned),
                collection_path: safe_path(field(search, "collection")).map(str::to_owned),
                types: (!types.is_empty()).then_some(types),
                label: section_label(search, lang, fallback_label),
                source: short_plugin_name(field(plugin, "name").and_then(Value::as_str).unwrap_or_default()),
            })
        })
        .collect()
}

/// Ce plugin cherche-t-il ce type de titre ?
pub fn provider_accepts(provider: &SearchProvider, kind: Option<ExternalKind>) -> bool {
    match (kind, &provider.types) {
        (Some(kind), Some(types)) => types.contains(&kind),
        _ => true,
    }
}

pub fn provider_url(
    provider: &SearchProvider,
    query: &str,
    lang: &str,
    limit: u32,
    kind: Option<ExternalKind>,
) -> String {
    let limit = limit.to_string();
    let mut pairs = vec![("q", query), ("lang", lang), ("limit", limit.as_str())];
    if let Some(kind) = kind {
        pairs.push(("type", kind.as_str()));
    }
    plugin_url(&provider.plugin_id, &provider.path, &pairs)
}

/// Une personne dont on veut la filmographie hors bibliothèque.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchPerson")]
pub struct SearchPerson {
    pub name: String,
    pub tmdb_id: Option<String>,
    /// Le rôle par lequel on l'a atteinte (le type Jellyfin du crédit).
    #[serde(default)]
    #[ts(optional)]
    pub role: Option<String>,
}

/// La filmographie d'une personne chez ce plugin ; rien s'il ne la déclare pas.
pub fn person_provider_url(provider: &SearchProvider, person: &SearchPerson, lang: &str, limit: u32) -> Option<String> {
    let path = provider.person_path.as_deref()?;
    let limit = limit.to_string();
    let mut pairs = vec![
        ("name", person.name.as_str()),
        ("lang", lang),
        ("limit", limit.as_str()),
    ];
    if let Some(tmdb) = person.tmdb_id.as_deref() {
        pairs.push(("tmdb", tmdb));
    }
    // `^[A-Za-z]{1,30}$` : un rôle qui n'est pas un simple mot ne part pas.
    let plain = |role: &&str| (1..=30).contains(&role.len()) && role.bytes().all(|byte| byte.is_ascii_alphabetic());
    if let Some(role) = person.role.as_deref().filter(plain) {
        pairs.push(("role", role));
    }
    Some(plugin_url(&provider.plugin_id, path, &pairs))
}

/// Les volets d'une saga que la bibliothèque n'a pas, chez ce plugin.
pub fn collection_provider_url(
    provider: &SearchProvider,
    collection_id: i64,
    lang: &str,
    limit: u32,
) -> Option<String> {
    let path = provider.collection_path.as_deref()?;
    let (tmdb, limit) = (collection_id.to_string(), limit.to_string());
    Some(plugin_url(
        &provider.plugin_id,
        path,
        &[("tmdb", tmdb.as_str()), ("lang", lang), ("limit", limit.as_str())],
    ))
}

/// « Le plugin est présent ET activé » — lu sur la liste de `/api/plugins/active`.
pub fn is_plugin_active(plugins: &[Value], id: &str) -> bool {
    plugins.iter().any(|plugin| {
        plugin_id(plugin) == Some(id) && field(plugin, "configEnabled").and_then(Value::as_bool) == Some(true)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_introduces_itself_by_its_first_part() {
        assert_eq!(short_plugin_name("Guet — catalogue (unofficial)"), "Guet");
        assert_eq!(short_plugin_name("Guet - catalogue – suite"), "Guet");
        assert_eq!(short_plugin_name("Demi-mot"), "Demi-mot");
        assert_eq!(short_plugin_name("  — sans nom"), "  — sans nom");
        assert_eq!(short_plugin_name(" Guet\u{00a0}–\tcatalogue"), "Guet");
        assert_eq!(short_plugin_name(""), "");
    }
}

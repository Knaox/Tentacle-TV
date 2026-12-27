//! Les RÉSULTATS d'une recherche hors bibliothèque, lus sans rien croire :
//! titre, image, lien vers une page de l'extension, pastille. Pendant de
//! `readExternalResponse` et `withoutLibraryTwins` (`pluginSearch.ts`), et de
//! la relecture d'une réponse incomplète (`useExternalSearch.ts`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::search::{ExternalKind, SearchProvider};
use super::text::{
    ExtBadge, bounded_text, field, is_integer, is_safe_integer, number, object_like, read_badge, safe_href, safe_image,
};
use crate::library::search::text::normalize_search;

const MAX_ITEMS: usize = 20;
/// Deux lettres : en dessous, une recherche hors bibliothèque n'a pas de sens.
pub const MIN_QUERY: usize = 2;
/// Réponse incomplète : on repasse vite, mais pas indéfiniment.
pub const REFETCH_MS: u64 = 450;
pub const MAX_REFETCHES: u32 = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchItem")]
pub struct ExternalSearchItem {
    pub id: String,
    pub kind: ExternalKind,
    pub title: String,
    pub year: Option<f64>,
    pub subtitle: Option<String>,
    pub image_url: Option<String>,
    /// Une route de Tentacle — la page de l'extension qui montre ce titre.
    pub href: String,
    pub badge: Option<ExtBadge>,
    /// L'identifiant TMDB du titre, quand l'extension le donne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tmdb_id: Option<i64>,
    /// La clé de ce titre (« movie:603 ») : son état, sa demande, ses marques se demandent par elle. Posée par la recherche
    /// (`remote::search`), jamais par l'extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchResult")]
pub struct ExternalSearchResult {
    pub provider: SearchProvider,
    pub query: String,
    pub correction: Option<String>,
    /// Faux : l'extension a répondu vite avec ce qu'elle avait, la suite arrive.
    pub complete: bool,
    pub items: Vec<ExternalSearchItem>,
    pub more_href: Option<String>,
}

fn read_item(raw: &Value) -> Option<ExternalSearchItem> {
    let raw = object_like(Some(raw))?;
    let title = bounded_text(field(raw, "title"), 200)?;
    let href = safe_href(field(raw, "href"))?;
    let id = bounded_text(field(raw, "id"), 100)?;
    let series = field(raw, "kind").and_then(Value::as_str) == Some("series");
    Some(ExternalSearchItem {
        id,
        kind: if series {
            ExternalKind::Series
        } else {
            ExternalKind::Movie
        },
        title,
        year: number(field(raw, "year")),
        subtitle: bounded_text(field(raw, "subtitle"), 120),
        image_url: safe_image(field(raw, "imageUrl")),
        href,
        badge: read_badge(raw),
        tmdb_id: number(field(raw, "tmdbId"))
            .filter(|id| is_safe_integer(*id) && *id > 0.0)
            .map(|id| id as i64),
        key: None,
    })
}

/// Une réponse d'extension, validée champ par champ. Illisible : rien, la section se tait.
pub fn read_external_response(raw: Option<&Value>, provider: &SearchProvider) -> Option<ExternalSearchResult> {
    let raw = object_like(raw)?;
    let mut items: Vec<ExternalSearchItem> = Vec::new();
    for entry in field(raw, "items")?.as_array()? {
        let Some(item) = read_item(entry) else { continue };
        if items.iter().any(|seen| seen.id == item.id) {
            continue;
        }
        items.push(item);
        if items.len() >= MAX_ITEMS {
            break;
        }
    }
    Some(ExternalSearchResult {
        provider: provider.clone(),
        query: field(raw, "query")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        correction: bounded_text(field(raw, "correction"), 120),
        complete: field(raw, "complete").and_then(Value::as_bool) != Some(false),
        items,
        more_href: safe_href(field(raw, "moreHref")),
    })
}

/// La DERNIÈRE relecture permise rend une réponse définitive : marquée
/// complète, elle arrête les relectures. `updates` : les réponses déjà reçues.
pub fn finalize_external_result(result: Option<ExternalSearchResult>, updates: u32) -> Option<ExternalSearchResult> {
    let result = result?;
    let last = updates + 1 >= MAX_REFETCHES;
    Some(ExternalSearchResult {
        complete: result.complete || last,
        ..result
    })
}

/// La forme pliée d'un texte (`foldForSearch`, `searchText.ts`) : les
/// séparateurs et ligatures que la décomposition laisse entiers, puis le
/// pliage commun de la recherche.
pub fn fold_for_search(value: &str) -> String {
    let mut folded = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '…' | '¡' | '¿' | '®' | '™' | '©' | '°' | '•' | '†' | '‡' | '§' | '¶' => folded.push(' '),
            'œ' | 'Œ' => folded.push_str("oe"),
            'æ' | 'Æ' => folded.push_str("ae"),
            'ß' => folded.push_str("ss"),
            'ø' | 'Ø' => folded.push('o'),
            'đ' | 'Đ' => folded.push('d'),
            'ł' | 'Ł' => folded.push('l'),
            'ı' => folded.push('i'),
            other => folded.push(other),
        }
    }
    normalize_search(&folded)
}

/// `String(n)` pour une année : un entier s'écrit sans décimale.
fn js_number_text(value: f64) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else if is_integer(value) && value.abs() < 1e21 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

/// Un titre de la bibliothèque, réduit à ce que le filet compare.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtLibraryTwin")]
pub struct LibraryTwin {
    pub name: String,
    #[serde(default)]
    #[ts(optional)]
    pub year: Option<f64>,
}

fn twin_key(title: &str, year: Option<f64>) -> String {
    format!(
        "{}|{}",
        fold_for_search(title),
        year.map(js_number_text).unwrap_or_default()
    )
}

/// Ce que la bibliothèque a déjà ne se propose pas une seconde fois : même
/// titre (plié) et même année.
pub fn without_library_twins(items: &[ExternalSearchItem], library: &[LibraryTwin]) -> Vec<ExternalSearchItem> {
    let owned: Vec<String> = library.iter().map(|twin| twin_key(&twin.name, twin.year)).collect();
    items
        .iter()
        .filter(|item| !owned.contains(&twin_key(&item.title, item.year)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_written_like_javascript_writes_it() {
        assert_eq!(js_number_text(2021.0), "2021");
        assert_eq!(js_number_text(-0.0), "0");
        assert_eq!(js_number_text(1999.5), "1999.5");
    }

    #[test]
    fn the_last_allowed_reading_is_final() {
        let provider = SearchProvider {
            plugin_id: "guet".to_owned(),
            path: "/search".to_owned(),
            person_path: None,
            collection_path: None,
            types: None,
            label: "Ailleurs".to_owned(),
            source: "Guet".to_owned(),
        };
        let pending = ExternalSearchResult {
            provider,
            query: "du".to_owned(),
            correction: None,
            complete: false,
            items: Vec::new(),
            more_href: None,
        };
        assert_eq!(
            finalize_external_result(Some(pending.clone()), 4).map(|result| result.complete),
            Some(false)
        );
        assert_eq!(
            finalize_external_result(Some(pending), 5).map(|result| result.complete),
            Some(true)
        );
        assert_eq!(finalize_external_result(None, 9), None);
    }
}

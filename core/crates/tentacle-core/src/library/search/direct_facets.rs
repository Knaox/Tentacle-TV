//! Les GENRES et STUDIOS d'une saisie, en direct (REC-27) — la règle du serveur (`matchFacet`,
//! `facets` de `searchService.ts`) : un nom dont CHAQUE mot de la saisie commence un mot, du plus
//! fourni au moins, chacun avec le nombre de films et séries que le compte y voit. Jellyfin seul ne
//! le sait pas : `/Genres?searchTerm=` cherche dans tout le nom, et son `ItemCounts` y rend le même
//! nombre pour chaque genre (relevé au banc : « Action 127 », « Animation 127 »…). Chaque nom gardé
//! est donc compté (`Items?Genres=…&Limit=0`), de front.

use std::pin::Pin;

use serde_json::{Value, json};

use super::text::normalize_search;
use crate::library::remote::fetch::{Remote, join_all};

/// Combien de noms Jellyfin propose avant le tri par la règle.
const CANDIDATES: &str = "50";

/// `matchFacet` : chaque mot de la saisie commence un mot du nom (plié).
pub fn facet_matches(name: &str, query: &str) -> bool {
    let terms: Vec<String> = normalize_search(query)
        .split(' ')
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    if terms.is_empty() {
        return false;
    }
    let folded = normalize_search(name);
    let words: Vec<&str> = folded.split(' ').collect();
    terms
        .iter()
        .all(|term| words.iter().any(|word| word.starts_with(term.as_str())))
}

/// Les noms, comptés, du plus fourni au moins ; un nom que le compte ne voit nulle part tombe.
pub async fn facet_hits(remote: &Remote, path: &str, query: &str, limit: usize) -> Vec<Value> {
    let listed: Result<Value, _> = remote
        .get(
            path,
            &[
                ("searchTerm", query),
                ("userId", remote.user_id.as_str()),
                ("Limit", CANDIDATES),
                ("IncludeItemTypes", "Movie,Series"),
                ("Recursive", "true"),
            ],
        )
        .await;
    let names: Vec<String> = listed
        .ok()
        .and_then(|page| page.get("Items").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|facet| facet.get("Name").and_then(Value::as_str).map(str::to_owned))
        .filter(|name| facet_matches(name, query))
        .collect();
    let field = if path == "/Studios" { "Studios" } else { "Genres" };
    type Count<'a> = Pin<Box<dyn std::future::Future<Output = f64> + 'a>>;
    let counts: Vec<Count> = names
        .iter()
        .map(|name| {
            let name = name.clone();
            Box::pin(async move {
                let page: Result<Value, _> = remote
                    .get(
                        &remote.user_path("Items"),
                        &[
                            ("Recursive", "true"),
                            ("IncludeItemTypes", "Movie,Series"),
                            (field, name.as_str()),
                            ("Limit", "0"),
                        ],
                    )
                    .await;
                page.ok()
                    .and_then(|page| page.get("TotalRecordCount").and_then(Value::as_f64))
                    .unwrap_or(0.0)
            }) as Count
        })
        .collect();
    let counted = join_all(counts).await;
    let mut hits: Vec<(String, f64)> = names
        .into_iter()
        .zip(counted)
        .filter(|(_, count)| *count > 0.0)
        .collect();
    // `sort` stable : à égalité, l'ordre de Jellyfin.
    hits.sort_by(|a, b| b.1.total_cmp(&a.1));
    hits.truncate(limit);
    hits.into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect()
}

/// Combien de films et de séries de la bibliothèque portent cette personne : `/Persons` ne le dit
/// pas (même avec `Fields=ItemCounts`, relevé sur Jellyfin 10.11) — une demande de compte, sans titre.
pub(super) async fn person_title_count(remote: &Remote, person: &Value) -> f64 {
    let Some(id) = person.get("Id").and_then(Value::as_str) else {
        return 0.0;
    };
    let query = [
        ("PersonIds", id),
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("Limit", "0"),
        ("EnableTotalRecordCount", "true"),
    ];
    let page: Result<Value, _> = remote.get(&remote.user_path("Items"), &query).await;
    page.ok()
        .and_then(|page| page.get("TotalRecordCount").and_then(Value::as_f64))
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_typed_word_starts_a_word_of_the_name() {
        assert!(facet_matches("Action", "a"));
        assert!(facet_matches("Science-Fiction", "fic"));
        assert!(facet_matches("Téléfilm", "tele"));
        assert!(
            !facet_matches("Drame", "a"),
            "« a » est DANS le nom, il ne commence aucun mot"
        );
        assert!(facet_matches("Blender Animation Studio", "anim stud"));
        assert!(!facet_matches("Blender Animation Studio", "anim zz"));
        assert!(!facet_matches("Action", "  "));
    }
}

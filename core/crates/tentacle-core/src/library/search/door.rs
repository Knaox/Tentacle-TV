//! Ce que la porte rend de la recherche (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::text::{fallback_term, matches_search, normalize_search, rank_results, search_score};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SearchIntent {
    /// Des textes prêts à être comparés (sans accent, casse ni ponctuation).
    #[serde(rename = "searchNormalize")]
    SearchNormalize { values: Vec<String> },
    /// Le terme de repli d'une saisie de plusieurs mots.
    #[serde(rename = "searchFallbackTerm")]
    SearchFallbackTerm { query: String },
    /// À quel point des titres répondent à une saisie.
    #[serde(rename = "searchScores")]
    SearchScores { candidates: Vec<String>, query: String },
    /// Une réponse élargie, reclassée sur la saisie complète.
    #[serde(rename = "searchRank")]
    SearchRank { items: Vec<MediaItem>, query: String },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchScore {
    #[ts(type = "number")]
    pub score: i64,
    pub matches: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SearchAnswer {
    #[serde(rename = "searchNormalize")]
    SearchNormalize(Vec<String>),
    #[serde(rename = "searchFallbackTerm")]
    SearchFallbackTerm(Option<String>),
    #[serde(rename = "searchScores")]
    SearchScores(Vec<SearchScore>),
    #[serde(rename = "searchRank")]
    SearchRank(Vec<MediaItem>),
}

pub fn handle(intent: SearchIntent) -> SearchAnswer {
    match intent {
        SearchIntent::SearchNormalize { values } => {
            SearchAnswer::SearchNormalize(values.iter().map(|value| normalize_search(value)).collect())
        }
        SearchIntent::SearchFallbackTerm { query } => SearchAnswer::SearchFallbackTerm(fallback_term(&query)),
        SearchIntent::SearchScores { candidates, query } => SearchAnswer::SearchScores(
            candidates
                .iter()
                .map(|candidate| SearchScore {
                    score: search_score(candidate, &query),
                    matches: matches_search(candidate, &query),
                })
                .collect(),
        ),
        SearchIntent::SearchRank { items, query } => SearchAnswer::SearchRank(rank_results(&items, &query)),
    }
}

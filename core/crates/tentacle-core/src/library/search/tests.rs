//! La parité de la recherche, PAR LA PORTE (cas communs de `core/parity/library/`).

use crate::library::testing::assert_door_parity;

#[test]
fn the_text_search_matches_the_typescript_rule() {
    assert_door_parity("searchNormalize", "search-normalize.cases.json", 1);
    assert_door_parity("searchFallbackTerm", "search-fallback-term.cases.json", 10);
    assert_door_parity("searchScores", "search-scores.cases.json", 12);
    assert_door_parity("searchRank", "search-rank.cases.json", 4);
}

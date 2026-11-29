//! La parité de la fiche, PAR LA PORTE (cas communs de `core/parity/library/`).

use crate::library::testing::assert_door_parity;

#[test]
fn the_watch_state_matches_the_typescript_rule() {
    assert_door_parity("watchStatus", "watch-status.cases.json", 1);
    assert_door_parity("formatPosition", "format-position.cases.json", 8);
    assert_door_parity("episodeCode", "episode-code.cases.json", 6);
    assert_door_parity("seriesWatchState", "series-watch-state.cases.json", 12);
    assert_door_parity("seriesPlayTarget", "series-play-target.cases.json", 5);
}

#[test]
fn the_season_selection_matches_the_typescript_rule() {
    assert_door_parity("seasonSelection", "season-selection.cases.json", 14);
    assert_door_parity("adjacentSeasons", "adjacent-seasons.cases.json", 6);
}

#[test]
fn card_ratings_and_images_match_the_typescript_rule() {
    assert_door_parity("cardRatings", "card-ratings.cases.json", 4);
    assert_door_parity("ratingIdentities", "rating-identities.cases.json", 3);
    assert_door_parity("cardImages", "card-images.cases.json", 2);
}

#[test]
fn the_person_page_matches_the_typescript_rule() {
    assert_door_parity("personProfile", "person-profile.cases.json", 30);
    assert_door_parity("personFacets", "person-facets.cases.json", 6);
}

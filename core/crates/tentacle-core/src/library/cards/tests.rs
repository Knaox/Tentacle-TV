//! La parité des cartes, PAR LA PORTE : chaque cas commun de
//! `core/parity/library/` est une intention `library.*`, et la réponse du
//! cœur doit valoir ce que le TypeScript rend.

use crate::library::testing::assert_door_parity;

#[test]
fn card_markers_match_the_typescript_rule() {
    assert_door_parity("cardMarkers", "card-markers.cases.json", 20);
    assert_door_parity("cardStatusPill", "card-status-pill.cases.json", 15);
}

#[test]
fn card_overlay_matches_the_typescript_rule() {
    assert_door_parity("cardOverlay", "card-overlay.cases.json", 8);
}

#[test]
fn external_card_overlay_matches_the_typescript_rule() {
    assert_door_parity("externalCardOverlay", "external-card-overlay.cases.json", 3);
}

#[test]
fn quality_badges_match_the_typescript_rule() {
    assert_door_parity("qualityBadges", "quality-badges.cases.json", 4);
    assert_door_parity("fitQualityBadges", "fit-quality-badges.cases.json", 100);
}

#[test]
fn row_keys_and_shifts_match_the_typescript_rule() {
    assert_door_parity("rowKeys", "row-keys.cases.json", 6);
    assert_door_parity("rowShift", "row-shift.cases.json", 11);
}

#[test]
fn held_row_matches_the_typescript_rule() {
    assert_door_parity("heldRow", "held-row.cases.json", 9);
}

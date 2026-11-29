//! La parité de l'accueil, PAR LA PORTE (cas communs de `core/parity/library/`).

use crate::library::testing::assert_door_parity;

#[test]
fn the_home_layout_matches_the_typescript_rule() {
    assert_door_parity("homeRowsReconcile", "home-rows-reconcile.cases.json", 10);
    assert_door_parity("homeRowsVisible", "home-rows-visible.cases.json", 6);
    assert_door_parity("homeRowsMergeHidden", "home-rows-merge-hidden.cases.json", 6);
    assert_door_parity("homeRowState", "home-row-state.cases.json", 8);
    assert_door_parity("homeServedRecoRow", "home-served-reco-row.cases.json", 5);
    assert_door_parity("homeFirstServedRecoRow", "home-first-served-reco-row.cases.json", 4);
    assert_door_parity("homeRowMove", "home-row-move.cases.json", 8);
}

#[test]
fn resume_and_next_up_match_the_typescript_rule() {
    assert_door_parity("resumeRow", "resume-row.cases.json", 3);
    assert_door_parity("nextUpStale", "next-up-stale.cases.json", 3);
    assert_door_parity("nextUpSmart", "next-up-smart.cases.json", 3);
    assert_door_parity("nextUpRealign", "next-up-realign.cases.json", 3);
    assert_door_parity("nextUpAgainstResume", "next-up-against-resume.cases.json", 3);
    assert_door_parity("nextUpRow", "next-up-row.cases.json", 6);
}

#[test]
fn latest_additions_match_the_typescript_rule() {
    assert_door_parity("latestRuns", "latest-runs.cases.json", 4);
    assert_door_parity("latestCaptions", "latest-captions.cases.json", 1);
    assert_door_parity("libraryEmpty", "library-empty.cases.json", 8);
}

#[test]
fn the_hero_matches_the_typescript_rule() {
    assert_door_parity("heroPick", "hero-pick.cases.json", 14);
    assert_door_parity("heroImages", "hero-images.cases.json", 2);
    assert_door_parity("heroModes", "hero-modes.cases.json", 8);
}

#[test]
fn the_latest_grouping_matches_the_backend_rule() {
    assert_door_parity("latestPlan", "latest-plan.cases.json", 12);
    assert_door_parity("latestAssemble", "latest-assemble.cases.json", 3);
}

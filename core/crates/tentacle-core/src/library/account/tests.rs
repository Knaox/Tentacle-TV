//! La parité des données du compte, PAR LA PORTE.

use crate::library::testing::assert_door_parity;

#[test]
fn the_watchlist_progress_matches_the_typescript_rule() {
    assert_door_parity("watchlistProgress", "watchlist-progress.cases.json", 2);
    assert_door_parity("watchlistStage", "watchlist-stage.cases.json", 6);
    assert_door_parity("watchlistResumeQueue", "watchlist-resume-queue.cases.json", 3);
}

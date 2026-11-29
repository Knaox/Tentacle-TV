//! Les ajouts en direct : la parité du relais PAR LA PORTE, et la table des
//! clés de cache (recopiée de `useHomeWebSocket.ts`, où elle n'est pas exportée).

use super::relay::carousel_query_keys;
use crate::library::testing::assert_door_parity;

#[test]
fn the_live_relay_matches_the_backend_rule() {
    assert_door_parity("liveJellyfinEvents", "live-jellyfin-events.cases.json", 5);
}

#[test]
fn a_carousel_invalidates_its_cache_keys() {
    let keys = |carousel| carousel_query_keys(carousel).concat();
    assert_eq!(keys("continue_watching"), ["resume-items", "next-up"]);
    assert_eq!(keys("recently_added"), ["latest-items", "libraries"]);
    assert_eq!(keys("next_up"), ["next-up"]);
    assert_eq!(keys("trending"), ["featured"]);
    assert_eq!(keys("featured"), ["featured"]);
    assert_eq!(
        keys("watchlist"),
        ["watchlist", "watchlist-series-ids", "watchlist-pending"]
    );
    assert_eq!(keys("favorites"), ["favorites", "favorite-series-ids"]);
    assert_eq!(keys("watched"), ["watched-items"]);
    assert_eq!(keys("notifications"), ["notifications"]);
    // Une rangée inconnue (une extension) : sa propre clé.
    assert_eq!(keys("octave_recent"), ["octave_recent"]);
}

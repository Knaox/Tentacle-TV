//! L'accueil et la recherche d'Octave EN DIRECT partent DE FRONT (F-8, vague 4F) : quatre lectures
//! indépendantes ne coûtent qu'UN aller-retour — sur le faux réseau à latence, le temps simulé le dit.

use serde_json::json;

use super::tests::{music, ok};
use crate::host::testing::{TestHost, path_and_query};

const ROUND_TRIP_MS: u64 = 40;

/// Un Jellyfin qui répond « rien » à chaque liste, après un aller-retour.
fn slow_jellyfin() -> TestHost {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        (path.starts_with("/Items") || path.starts_with("/Artists")).then(|| ok(json!({ "Items": [] })))?
    });
    host.http.latency(&host.time, ROUND_TRIP_MS);
    host
}

#[test]
fn in_direct_mode_the_home_reads_its_four_rows_at_once() {
    let host = slow_jellyfin();
    let (before, sent) = (host.time.elapsed_ms(), host.http.requests().len());
    let home = music(&host, json!({ "call": "home" }));
    assert_eq!(
        home["data"],
        json!({ "recentlyPlayed": [], "recentlyAdded": [], "mostPlayed": [], "playlists": [] })
    );
    assert_eq!(host.http.requests().len() - sent, 4, "{:?}", host.http.urls());
    assert_eq!(
        host.time.elapsed_ms() - before,
        ROUND_TRIP_MS,
        "quatre lectures, un seul aller-retour"
    );
}

#[test]
fn in_direct_mode_a_search_reads_its_four_kinds_at_once() {
    let host = slow_jellyfin();
    let (before, sent) = (host.time.elapsed_ms(), host.http.requests().len());
    let found = music(&host, json!({ "call": "search", "q": "aube", "limit": 20 }));
    assert_eq!(found["data"]["tracks"], json!([]));
    assert_eq!(found["data"]["playlists"], json!([]));
    assert_eq!(host.http.requests().len() - sent, 4, "{:?}", host.http.urls());
    assert_eq!(host.time.elapsed_ms() - before, ROUND_TRIP_MS);
    assert_eq!(found["data"]["tookMs"], json!(ROUND_TRIP_MS));
}

#[test]
fn in_direct_mode_a_refused_row_refuses_the_home() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let url = &request.url;
        if url.contains("IncludeItemTypes=MusicAlbum") {
            return Some(Ok(crate::host::testing::json_response(500, "{}")));
        }
        path_and_query(url)
            .starts_with("/Items")
            .then(|| ok(json!({ "Items": [] })))?
    });
    let home = music(&host, json!({ "call": "home" }));
    assert_eq!(home, json!({ "status": "refused", "code": "jellyfin_error" }));
}

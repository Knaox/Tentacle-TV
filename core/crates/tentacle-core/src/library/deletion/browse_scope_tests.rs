//! Le relevé d'une bibliothèque d'après l'état de sa BARRE (`scope.kind = browse`) :
//! la requête est celle de sa grille.

use serde_json::json;

use super::tests::{A, answer_library, ask};
use crate::host::testing::TestHost;

#[test]
fn the_browse_scope_reads_the_library_as_its_grid_does() {
    let host = TestHost::with_direct_session();
    answer_library(&host);
    let state = json!({ "search": "alp", "genreIds": ["g1"], "studioIds": [], "platformIds": [], "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": null, "isFavorite": false, "audioLang": null,
        "subtitleLang": null, "sortBy": "SortName", "sortOrder": "Ascending" });
    let reply = ask(
        &host,
        json!({ "type": "deletionIndex", "scope": { "kind": "browse", "libraryId": "lib", "state": state } }),
    );
    assert_eq!(reply["data"]["entries"][0]["id"], A, "{reply}");
    let url = host.http.last().unwrap().url;
    assert!(url.contains("GenreIds=g1") && url.contains("searchTerm=alp"), "{url}");
}

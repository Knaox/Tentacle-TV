//! Ce que la page montre, et ce qu'un geste y change avant le serveur.

use serde_json::{Value, json};

use super::{ID, bench, titles, track};
use crate::host::HttpMethod;

#[test]
fn a_playlist_is_one_question_its_waits_and_its_suggestions_in_place() {
    let bench = bench();
    {
        let mut server = bench.server.borrow_mut();
        server.pending = json!({ "items": [{ "operationId": "o1", "externalId": "x", "kind": "playlistAdd", "playlistId": ID,
            "position": 1, "track": track("ext:demo:x", "Datte"), "state": "pending", "createdAt": 5 }] });
        server.enrich = json!({ "playlistId": ID, "offered": true, "enabled": true, "preparing": false, "keepAfterPlays": 3,
            "suggestions": [
                { "id": "s1", "track": track("ext:demo:s1", "Figue"), "after": "jf:a", "plays": 4, "keepOffline": true },
                { "id": "s2", "track": track("ext:demo:s2", "Goyave"), "after": null, "plays": 0, "keepOffline": false }] });
    }
    let page = bench.page();
    assert_eq!(
        titles(&page),
        ["Goyave", "Citron", "Datte", "Abricot", "Figue", "Banane"]
    );
    assert_eq!(page["total"], 4, "une suggestion n'est pas un titre de la playlist");
    assert_eq!(page["natural"], json!([1, 2, 3, 5]));
    assert_eq!(
        page["kept"],
        json!([1, 2, 3, 4, 5]),
        "seule la suggestion assez écoutée se garde"
    );
    assert_eq!(page["durationMs"], 4_000.0);
    assert_eq!(page["rows"][2]["pending"]["operationId"], "o1");
    assert_eq!(page["rows"][2]["rowKey"], "pending:o1");
    assert_eq!(page["rows"][4]["suggestion"]["id"], "s1");
    assert_eq!(page["enrich"]["count"], 2);
    let playlist = &page["playlist"];
    assert_eq!((&playlist["canRemove"], &playlist["total"]), (&json!(true), &json!(4)));
    assert!(playlist.get("entries").is_none(), "ses titres sont dans les rangées");
    assert_eq!(page["filters"], json!(["all", "library", "elsewhere", "unplayed"]));
}

#[test]
fn a_sort_and_a_move_are_seen_before_the_server_knows() {
    let bench = bench();
    bench.page();
    bench.server.borrow_mut().refuses = true;
    let before = bench.host.http.requests().len();
    let sorted = bench.octave(json!({ "type": "listSortBy", "key": format!("playlist:{ID}"), "sort": "title" }));
    assert_eq!(titles(&sorted), ["Abricot", "Banane", "Citron"]);
    assert_eq!(
        (&sorted["sort"], &sorted["direction"]),
        (&json!("title"), &json!("asc"))
    );
    let read_again = bench.host.http.requests()[before..]
        .iter()
        .filter(|request| request.method == HttpMethod::Get)
        .count();
    assert_eq!(read_again, 0, "composée de ce que le moteur tient");
    // Glissé depuis l'ordre AFFICHÉ : il devient l'ordre à soi.
    let moved =
        bench.octave(json!({ "type": "listMoveRow", "key": format!("playlist:{ID}"), "rowKey": "e-jf:c", "to": 0 }));
    assert_eq!(titles(&moved), ["Citron", "Abricot", "Banane"]);
    assert_eq!(moved["sort"], "custom");
    let waiting = bench.octave(json!({ "type": "orderPending" }));
    let targets: Vec<&str> = waiting
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|write| write["target"].as_str())
        .collect();
    assert!(
        targets.contains(&format!("prefs:playlist:{ID}").as_str()),
        "{targets:?}"
    );
    assert!(
        targets.contains(&format!("order:{ID}").as_str()),
        "à soi seul : l'ordre de Jellyfin suit ({targets:?})"
    );
}

#[test]
fn a_shared_playlist_keeps_the_order_to_oneself() {
    let bench = bench();
    bench.server.borrow_mut().playlist["sharing"] = json!({ "role": "owner", "right": "owner",
        "owner": { "userId": "me", "name": "Moi", "imageTag": null }, "members": [{ "userId": "x", "name": "X", "imageTag": null, "right": "add" }] });
    bench.page();
    bench.octave(json!({ "type": "listMoveRow", "key": format!("playlist:{ID}"), "rowKey": "e-jf:b", "to": 0 }));
    bench.host.settle();
    let orders = bench
        .host
        .http
        .requests()
        .iter()
        .filter(|request| request.method == HttpMethod::Put && request.url.contains("/order"))
        .count();
    assert_eq!(orders, 0);
}

#[test]
fn searching_and_filtering_only_name_the_rows() {
    let bench = bench();
    bench.page();
    let shown = |ask: Value| {
        let mut ask = ask;
        ask["type"] = json!("listShown");
        ask["key"] = json!(format!("playlist:{ID}"));
        bench.octave(ask)
    };
    let found = shown(json!({ "query": "artiste bana" }));
    assert_eq!(
        found,
        json!({ "rows": ["e-jf:b"], "count": 1, "filter": "all", "block": "search" })
    );
    let fresh = shown(json!({ "filter": "unplayed" }));
    assert_eq!(
        (&fresh["rows"], &fresh["block"]),
        (&json!(["e-jf:c"]), &json!("filter"))
    );
    // Un filtre sans objet ici retombe sur tout.
    assert_eq!(shown(json!({ "filter": "elsewhere" }))["filter"], "all");
    assert_eq!(
        bench.reads(&format!("/playlists/{ID}")),
        2,
        "la playlist et son Enrichir, une fois"
    );
}

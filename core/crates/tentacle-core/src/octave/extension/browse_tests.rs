//! La recherche et les suggestions d'une extension de musique, hors ligne : les réponses lues comme le TypeScript
//! (`musicSearchMerge.ts`, `useMusicSuggest.ts`), puis les appels par la porte — une extension de doublure.

use serde_json::{Value, json};

use super::*;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, path_and_query};
use crate::octave::extension::tests::ask;

const MBID_A: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const MBID_B: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

fn track(key: &str, recording: Option<&str>) -> Value {
    json!({ "key": key, "title": key, "mbids": { "recording": recording } })
}

fn album(key: &str, release: Option<&str>) -> Value {
    json!({ "key": key, "title": key, "mbids": { "release": release } })
}

#[test]
fn a_page_is_believed_only_in_its_shape() {
    assert_eq!(read_search_page(&json!(null), "q"), None);
    assert_eq!(
        read_search_page(&json!({ "tracks": [], "albums": [] }), "q"),
        None,
        "sans artistes : rien"
    );
    let raw = json!({ "complete": "oui", "cursor": "", "replace": true, "provisional": false,
        "tracks": [track("t1", None), { "title": "sans clé" }, null], "albums": [], "artists": [{ "key": "a1" }],
        "top": { "kind": "artist", "artist": { "key": "a1" }, "tracks": [track("t1", None), 4, track("t2", None), track("t3", None), track("t4", None)] },
        "playlists": [{ "key": "p1" }, { "nom": "sans clé" }] });
    let page = read_search_page(&raw, "aube").expect("une page");
    assert_eq!(page["query"], "aube");
    assert_eq!(
        (&page["complete"], &page["cursor"]),
        (&json!(false), &Value::Null),
        "ni vrai, ni curseur vide"
    );
    assert_eq!(page["replace"], true);
    assert_eq!(page.get("provisional"), None, "dit seulement quand il est vrai");
    assert_eq!(page["tracks"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        page["top"]["tracks"].as_array().map(Vec::len),
        Some(3),
        "trois titres au plus"
    );
    assert_eq!(page["playlists"], json!([{ "key": "p1" }]));
    // `top` absent n'est pas `top: null` ; un meilleur résultat sans forme vaut `null`.
    let bare = read_search_page(&json!({ "tracks": [], "albums": [], "artists": [] }), "q").expect("une page");
    assert_eq!((bare.get("top"), bare.get("playlists")), (None, None));
    assert_eq!(
        read_top(&json!({ "kind": "album", "album": { "titre": "sans clé" } })),
        Value::Null
    );
    assert_eq!(
        read_top(&json!({ "kind": "radio", "radio": { "key": "r" } })),
        Value::Null
    );
}

#[test]
fn the_library_wins_and_a_replacing_page_restarts_the_list() {
    let pages = [
        json!({ "complete": false, "cursor": "c1", "tracks": [track("t1", Some(MBID_A)), track("t2", None)], "albums": [album("al1", Some(MBID_B))],
            "artists": [{ "key": "a1" }], "top": { "kind": "track", "track": track("t1", None) } }),
        json!({ "complete": false, "cursor": "c2", "replace": true, "provisional": true, "tracks": [track("t3", None), track("t2", None)],
            "albums": [album("al1", Some(MBID_B)), album("al2", None)], "artists": [{ "key": "a1" }], "playlists": [{ "key": "p1" }] }),
        json!({ "complete": true, "cursor": null, "tracks": [track("t3", None), track("t4", Some(&MBID_A.to_uppercase()))], "albums": [],
            "artists": [{ "key": "a2" }], "top": null }),
    ];
    let merged = merge_pages(&pages, &[MBID_A.to_owned()], &[MBID_B.to_owned()]);
    let keys = |name: &str| -> Vec<String> {
        merged[name]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["key"].as_str().map(str::to_owned))
            .collect()
    };
    // La page qui REMPLACE sert de base ; chaque clé une fois ; le MBID que la bibliothèque a est retiré.
    assert_eq!(keys("tracks"), ["t3", "t2"]);
    assert_eq!(keys("albums"), ["al2"]);
    assert_eq!(keys("artists"), ["a1", "a2"]);
    assert_eq!(keys("playlists"), ["p1"]);
    assert_eq!(merged["top"], Value::Null, "la dernière page qui en dit un : aucun");
    assert_eq!(
        (&merged["complete"], &merged["provisional"]),
        (&json!(true), &json!(false))
    );
    // Aucune page : rien, et pas fini.
    let none = merge_pages(&[], &[], &[]);
    assert_eq!(
        (&none["complete"], none["tracks"].as_array().map(Vec::len)),
        (&json!(false), Some(0))
    );
    // Une page sans curseur est finie, même sans le dire.
    assert_eq!(
        merge_pages(&[json!({ "complete": false, "cursor": null })], &[], &[])["complete"],
        true
    );
}

#[test]
fn suggestions_are_believed_one_by_one() {
    let raw = json!({ "suggestions": [
        { "kind": "track", "title": "Aube", "text": "aube", "subtitle": 4, "playable": "no", "playableReason": "region" },
        { "kind": "artist", "title": "Artiste", "text": "artiste", "subtitle": "x", "playable": "no" },
        { "kind": "radio", "title": "x", "text": "x" }, { "kind": "album", "title": "sans texte" }, "rien" ] });
    assert_eq!(
        read_suggestions(&raw),
        [
            json!({ "kind": "track", "title": "Aube", "subtitle": null, "text": "aube", "playable": "no", "playableReason": "region" }),
            json!({ "kind": "artist", "title": "Artiste", "subtitle": "x", "text": "artiste" }),
        ]
    );
    assert!(read_suggestions(&json!({ "suggestions": "non" })).is_empty());
    let many: Vec<Value> = (0..30)
        .map(|i| json!({ "kind": "album", "title": format!("A{i}"), "text": "a" }))
        .collect();
    assert_eq!(read_suggestions(&json!({ "suggestions": many })).len(), 20);
}

const MUSIC: &str = r#"{ "search": "/music/search", "resolve": "/music/resolve", "suggest": "/music/suggest",
    "searchKinds": ["tracks", "albums"] }"#;

fn host() -> TestHost {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{ "version": "1.50.0" }"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = format!(r#"[{{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {MUSIC} }}]"#);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, &active);
    host
}

fn last_query(host: &TestHost, path: &str) -> String {
    host.http
        .requests()
        .iter()
        .rev()
        .map(|request| path_and_query(&request.url).to_owned())
        .find(|url| url.starts_with(path))
        .unwrap_or_default()
}

#[test]
fn through_the_door_a_search_asks_the_route_the_extension_declares() {
    let host = host();
    let page =
        r#"{ "complete": false, "cursor": "next", "tracks": [{ "key": "ext:demo:t1" }], "albums": [], "artists": [] }"#;
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/music/search", 200, page);
    let told = ask(
        &host,
        json!({ "call": "search", "q": "  aube ", "limit": 20 }),
        "extension",
    );
    assert_eq!((&told["query"], &told["cursor"]), (&json!("aube"), &json!("next")));
    assert_eq!(
        last_query(&host, "/api/plugins/demo/music/search"),
        "/api/plugins/demo/music/search?q=aube&limit=20&revise=1"
    );
    // La page suivante, une liste seule que l'extension déclare.
    ask(
        &host,
        json!({ "call": "search", "q": "aube", "limit": 20, "cursor": "next", "kind": "albums" }),
        "extension",
    );
    assert!(
        last_query(&host, "/api/plugins/demo/music/search")
            .ends_with("?q=aube&limit=20&cursor=next&revise=1&kind=albums")
    );
    // Une liste qu'elle ne sait pas rendre seule, ou une frappe trop courte : rien ne part.
    let before = host.http.requests().len();
    assert_eq!(
        ask(
            &host,
            json!({ "call": "search", "q": "aube", "limit": 20, "kind": "artists" }),
            "extension"
        ),
        Value::Null
    );
    assert_eq!(
        ask(&host, json!({ "call": "search", "q": "a", "limit": 20 }), "extension"),
        Value::Null
    );
    assert_eq!(host.http.requests().len(), before);
    // Une réponse sans forme : la page vide et finie.
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/music/search",
        200,
        r#"{ "oups": true }"#,
    );
    let empty = ask(
        &host,
        json!({ "call": "search", "q": "aube", "limit": 20 }),
        "extension",
    );
    assert_eq!(
        (&empty["complete"], empty["tracks"].as_array().map(Vec::len)),
        (&json!(true), Some(0))
    );
}

#[test]
fn through_the_door_the_merge_and_the_suggestions() {
    let host = host();
    let suggestions = r#"{ "suggestions": [{ "kind": "track", "title": "Aube", "text": "aube" }] }"#;
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/music/suggest", 200, suggestions);
    let told = ask(&host, json!({ "call": "suggest", "q": "aub", "limit": 8 }), "extension");
    assert_eq!(told[0]["title"], "Aube");
    assert_eq!(
        last_query(&host, "/api/plugins/demo/music/suggest"),
        "/api/plugins/demo/music/suggest?q=aub&limit=8"
    );
    assert_eq!(
        ask(&host, json!({ "call": "suggest", "q": "a", "limit": 8 }), "extension"),
        json!([])
    );
    // La fusion est une règle pure : elle se demande même sans extension.
    let pages = json!([{ "complete": true, "cursor": null, "tracks": [track("t1", Some(MBID_A))], "albums": [], "artists": [] }]);
    let merged = ask(
        &host,
        json!({ "call": "searchMerge", "pages": pages, "libraryRecordings": [MBID_A] }),
        "extension",
    );
    assert_eq!(
        (merged["tracks"].as_array().map(Vec::len), &merged["complete"]),
        (Some(0), &json!(true))
    );
}

#[test]
fn in_direct_mode_nothing_is_searched_and_nothing_fails() {
    let host = TestHost::with_direct_session();
    let before = host.http.requests().len();
    assert_eq!(
        ask(
            &host,
            json!({ "call": "search", "q": "aube", "limit": 20 }),
            "extension"
        ),
        Value::Null
    );
    assert_eq!(
        ask(
            &host,
            json!({ "call": "suggest", "q": "aube", "limit": 8 }),
            "extension"
        ),
        json!([])
    );
    assert_eq!(
        ask(&host, json!({ "call": "moods", "lang": "fr" }), "extension"),
        json!([])
    );
    assert_eq!(
        ask(
            &host,
            json!({ "call": "mood", "id": "chill", "lang": "fr" }),
            "extension"
        ),
        Value::Null
    );
    assert_eq!(host.http.requests().len(), before);
}

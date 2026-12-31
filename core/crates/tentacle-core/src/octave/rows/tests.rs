//! Des rangées prêtes : lisibles ou non, leur pochette, ce que la bibliothèque a déjà.

use serde_json::{Value, json};

use super::cover::{ArtworkStep, RowArtwork, ready};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::playability::PlayabilityPatch;
use crate::octave::state::OctaveState;

const BASE: &str = "https://tentacle.test";
const PLUGINS: &str = r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {
    "search": "/search", "resolve": "/resolve", "album": "/album", "artist": "/artist", "pending": "/pending" } }]"#;

/// Le serveur dit ce qu'il sait faire.
pub(in crate::octave) fn declares(host: &TestHost, capabilities: &[&str]) {
    let config = json!({ "version": "1.61.0", "capabilities": capabilities });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    let told = host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    assert_eq!(told["status"], "ok", "{told}");
}

pub(in crate::octave) fn octave(host: &TestHost, capabilities: &[&str]) {
    declares(host, capabilities);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, PLUGINS);
}

fn rows(host: &TestHost, kind: &str, call: Value) -> Value {
    let mut intent = json!({ "domain": "octave", "type": kind });
    for (name, value) in call.as_object().unwrap() {
        intent[name] = value.clone();
    }
    let told = host.ask(intent);
    assert_eq!(told["status"], "ok", "{told}");
    told["data"].clone()
}

pub(in crate::octave) fn track(key: &str, fields: Value) -> Value {
    let mut track = json!({ "key": key, "title": key, "artists": [{ "name": "A", "mbid": null }], "artworkUrl": null,
        "availability": "library", "jellyfinId": key.strip_prefix("jf:"), "external": null, "durationMs": 1_000 });
    if let Some(id) = key.strip_prefix("ext:demo:") {
        track["external"] = json!({ "pluginId": "demo", "id": id });
        track["availability"] = json!("remote");
    }
    for (name, value) in fields.as_object().unwrap() {
        track[name] = value.clone();
    }
    track
}

pub(in crate::octave) fn album(key: &str) -> Value {
    let outside = key.strip_prefix("ext:demo:");
    json!({ "key": key, "title": key, "artists": [], "kind": "album", "trackCount": 2, "artworkUrl": null,
        "jellyfinId": key.strip_prefix("jf:"), "external": outside.map(|id| json!({ "pluginId": "demo", "id": id })) })
}

#[test]
fn a_cover_is_ready_and_carries_no_token() {
    let own = ready("/api/music/artwork/a?tag=t", Some(BASE));
    assert_eq!(own.uri, format!("{BASE}/api/music/artwork/a?tag=t"));
    assert!(own.ours);
    let other = ready("https://images.example.org/a.jpg", Some(BASE));
    assert_eq!(
        (other.uri.as_str(), other.ours),
        ("https://images.example.org/a.jpg", false)
    );
    assert_eq!(
        serde_json::to_value(&other).unwrap(),
        json!({ "uri": "https://images.example.org/a.jpg" })
    );
    // Sans séance prête : telle quelle, jamais une adresse inventée.
    assert_eq!(ready("/api/x", None).uri, "/api/x");
    let step = |px: u32| ArtworkStep {
        px,
        uri: format!("{BASE}/api/plugins/demo/music/releases/art/x1/{px}"),
    };
    assert_eq!(
        ready("/api/plugins/demo/music/releases/art/x1/700", Some(BASE)),
        RowArtwork {
            uri: format!("{BASE}/api/plugins/demo/music/releases/art/x1/full"),
            ours: true,
            steps: vec![step(300), step(700), step(1_200)],
        }
    );
}

#[test]
fn every_row_of_an_answer_says_if_it_plays_and_shows_its_cover() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    host.context().with_state(|octave: &mut OctaveState| {
        let refused = PlayabilityPatch {
            playable: "no".to_owned(),
            reason: Some("region".to_owned()),
        };
        octave.book.announce([("ext:demo:appris".to_owned(), refused)]);
        octave.book.set_kept(["ext:demo:gardé".to_owned()]);
    });
    let home = json!({
        "recentlyPlayed": [
            track("jf:1", json!({ "artworkUrl": "/api/music/artwork/1" })),
            track("ext:demo:appris", json!({ "playable": "yes" })),
            track("ext:demo:gardé", json!({ "playable": "no" })),
            track("ext:demo:inconnu", json!({ "playable": "unknown" })),
        ],
        "recentlyAdded": [album("jf:al")],
        "playlists": [{ "jellyfinId": "p", "artworkUrl": null, "mosaic": ["/a", "/b", "/c", "/d"] }],
        "forYou": { "recentArtists": [{ "key": "jf:ar", "name": "X", "imageUrl": "/api/music/artwork/ar" }] },
    });
    host.http
        .json(HttpMethod::Get, "/api/music/home", 200, &home.to_string());
    let told = rows(&host, "musicRows", json!({ "call": "home" }));
    let played = &told["recentlyPlayed"];
    assert_eq!(played[0]["playability"], Value::Null);
    assert!(played[0].as_object().unwrap().contains_key("playability"));
    assert_eq!(
        played[0]["artwork"],
        json!({ "uri": format!("{BASE}/api/music/artwork/1"), "ours": true })
    );
    assert_eq!(
        played[1]["playability"],
        json!({ "state": "unplayable", "reason": "region", "greyed": true })
    );
    assert_eq!(played[2]["playability"], Value::Null, "gardé ici, il se lit");
    assert_eq!(played[3]["playability"]["state"], "unknown");
    assert_eq!(played[3]["artwork"], Value::Null);
    assert_eq!(told["playlists"][0]["covers"][3]["uri"], format!("{BASE}/d"));
    assert_eq!(told["forYou"]["recentArtists"][0]["artwork"]["ours"], true);
    // Le contrat, lui, est intact.
    assert_eq!(played[0]["artworkUrl"], "/api/music/artwork/1");
    let access = rows(&host, "artworkAccess", json!({}));
    assert_eq!(access["base"], BASE);
    assert!(
        access["signature"].as_str().unwrap().starts_with("api_key="),
        "{access}"
    );
}

/// La bibliothèque a « ext:demo:a », et l'album « ext:demo:al » en entier.
pub(in crate::octave) fn library(host: &TestHost) {
    host.http.handle(|request| {
        if path_and_query(&request.url) != "/api/music/match" {
            return None;
        }
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
        let has = |list: &Value, key: &str| {
            list.as_array()
                .is_some_and(|list| list.iter().any(|one| one["ref"] == key))
        };
        let mut tracks = Vec::new();
        let within = &body["albums"][0]["tracks"];
        if has(&body["tracks"], "ext:demo:a") || has(within, "ext:demo:a") {
            tracks.push(json!({ "ref": "ext:demo:a", "track": track("jf:a", json!({})) }));
        }
        let mut albums = Vec::new();
        if has(&body["albums"], "ext:demo:al") {
            albums.push(json!({ "ref": "ext:demo:al", "album": album("jf:al"), "coverage": "full", "tracks": [] }));
        }
        if has(&body["albums"], "ext:demo:part") {
            albums.push(
                json!({ "ref": "ext:demo:part", "album": album("jf:part"), "coverage": "partial", "tracks": [] }),
            );
        }
        Some(Ok(json_response(
            200,
            &json!({ "tracks": tracks, "albums": albums }).to_string(),
        )))
    });
}

#[test]
fn an_album_from_elsewhere_gives_way_to_the_library() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    library(&host);
    let mut outside = album("ext:demo:al");
    outside["tracks"] = json!([track("ext:demo:a", json!({})), track("ext:demo:b", json!({}))]);
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/album/al", 200, &outside.to_string());
    let told = rows(&host, "extensionRows", json!({ "call": "album", "id": "al" }));
    assert_eq!(told["libraryAlbumId"], "al");
    assert_eq!(told["tracks"][0]["key"], "jf:a");
    assert_eq!(told["tracks"][1]["key"], "ext:demo:b");
}

#[test]
fn an_artist_shows_the_albums_of_the_library_once_and_marks_the_others() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    library(&host);
    let artist = json!({ "key": "ext:demo:ar", "name": "X", "imageUrl": null,
        "topTracks": [track("ext:demo:a", json!({}))],
        "albums": [album("ext:demo:al"), album("jf:al"), album("ext:demo:part"), album("ext:demo:rien")] });
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/artist/ar", 200, &artist.to_string());
    let told = rows(&host, "extensionRows", json!({ "call": "artist", "id": "ar" }));
    let shown: Vec<(&str, &Value)> = told["albums"]
        .as_array()
        .unwrap()
        .iter()
        .map(|album| (album["key"].as_str().unwrap(), &album["ownership"]))
        .collect();
    assert_eq!(
        shown,
        [
            ("jf:al", &json!("full")),
            ("ext:demo:part", &json!("partial")),
            ("ext:demo:rien", &Value::Null)
        ]
    );
    assert_eq!(told["topTracks"][0]["key"], "jf:a");
}

#[test]
fn a_search_keeps_its_places_and_is_not_asked_again_when_the_library_grows() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    let page = json!({ "query": "x", "complete": true, "cursor": null,
        "top": { "kind": "track", "track": track("ext:demo:a", json!({})) },
        "tracks": [track("ext:demo:a", json!({})), track("ext:demo:b", json!({}))],
        "albums": [album("ext:demo:al")], "artists": [] });
    host.http.handle(move |request| {
        path_and_query(&request.url)
            .starts_with("/api/plugins/demo/search")
            .then(|| Ok(json_response(200, &page.to_string())))
    });
    let searched = || {
        let urls = host.http.urls();
        urls.iter()
            .filter(|url| url.contains("/api/plugins/demo/search"))
            .count()
    };
    let ask = || rows(&host, "extensionRows", json!({ "call": "search", "q": "xy" }));
    let before = ask();
    assert_eq!(before["tracks"][0]["key"], "ext:demo:a");
    assert!(before["tracks"][0].get("owned").is_none());
    library(&host);
    super::library_moved(&host.context());
    let after = ask();
    assert_eq!(searched(), 1, "seule la bibliothèque a bougé");
    assert_eq!(after["tracks"][0]["key"], "ext:demo:a", "rien ne bouge sous les yeux");
    assert_eq!(after["tracks"][0]["owned"]["track"]["key"], "jf:a");
    assert_eq!(after["top"]["track"]["owned"]["track"]["key"], "jf:a");
    assert_eq!(after["albums"][0]["owned"]["coverage"], "full");
    ask();
    assert_eq!(searched(), 2, "une relecture ordinaire redemande");
}

#[test]
fn what_a_list_waits_for_and_the_library_has_is_told_for_that_list_only() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    library(&host);
    let item = |kind: &str, playlist: Value| json!({ "operationId": "o", "kind": kind, "playlistId": playlist, "track": track("ext:demo:a", json!({})) });
    let pending = json!({ "items": [item("playlistAdd", json!("p1"))] });
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/pending", 200, &pending.to_string());
    let waiting = |list: &str| rows(&host, "waitingOwned", json!({ "list": list }));
    assert_eq!(waiting("p1")[0]["key"], "ext:demo:a");
    assert_eq!(waiting("p1")[0]["track"]["key"], "jf:a");
    assert_eq!(waiting("p2"), json!([]));
    assert_eq!(waiting("liked"), json!([]));
}

#[test]
fn a_server_that_cannot_match_changes_nothing_and_nothing_is_asked() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    let mut outside = album("ext:demo:al");
    outside["tracks"] = json!([track("ext:demo:a", json!({}))]);
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/album/al", 200, &outside.to_string());
    let told = rows(&host, "extensionRows", json!({ "call": "album", "id": "al" }));
    assert_eq!(
        (&told["libraryAlbumId"], &told["tracks"][0]["key"]),
        (&Value::Null, &json!("ext:demo:a"))
    );
    assert_eq!(host.http.count(HttpMethod::Post, "/api/music/match"), 0);
}

#[test]
fn a_gesture_is_not_a_list_and_a_failure_is_not_an_absence() {
    let host = TestHost::with_server_session();
    let provider = || host.ask(json!({ "domain": "octave", "type": "extension", "call": "provider" }));
    // Un démarrage sans réseau : le serveur n'a rien dit de lui, l'extension d'hier reste à l'écran.
    let unknown = provider();
    assert_eq!(unknown["status"], "refused", "{unknown}");
    let covers = host.ask(json!({ "domain": "octave", "type": "artworkAccess" }));
    assert_eq!(covers["data"]["base"], BASE, "les images déjà vues : {covers}");
    declares(&host, &["music.library"]);
    let refused = host
        .ask(json!({ "domain": "octave", "type": "musicRows", "call": "setFavorite", "id": "1", "favorite": true }));
    assert_eq!(refused["code"], "octave_invalid_input", "{refused}");
    // La liste des extensions n'a pas répondu : on ne sait pas, ce n'est pas « aucune ».
    let silent = provider();
    assert_eq!(silent["status"], "refused", "{silent}");
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
    let none = provider();
    assert_eq!((&none["status"], &none["data"]), (&json!("ok"), &Value::Null), "{none}");
}

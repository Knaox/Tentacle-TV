//! Les gestes, contre un serveur et une extension qui répondent.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::door::Event;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::OctaveEvent;
use crate::octave::rows::tests::declares;

const ID: &str = "cccccccccccccccccccccccccccccccc";
const PLUGINS: &str = r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {
    "search": "/search", "resolve": "/resolve", "pending": "/pending", "like": "/like", "playlistAdd": "/add",
    "rights": "/rights" } }]"#;

struct Bench {
    host: TestHost,
    /// Ce qui est parti (méthode, adresse, corps), lectures à part.
    sent: Rc<RefCell<Vec<(HttpMethod, String, Value)>>>,
    hearts: Rc<RefCell<Vec<(String, bool)>>>,
}

fn track(key: &str) -> Value {
    let outside = key.strip_prefix("ext:demo:");
    json!({ "key": key, "title": key, "artists": [{ "name": key, "mbid": null }], "album": null,
        "jellyfinId": key.strip_prefix("jf:"), "external": outside.map(|id| json!({ "pluginId": "demo", "id": id })),
        "availability": if outside.is_some() { "remote" } else { "library" }, "durationMs": 1_000, "favorite": false,
        "artworkUrl": null, "mbids": { "recording": null } })
}

/// `rights` : les droits que dit l'extension ; `refuses` : ce que le serveur refuse d'écrire (le début de l'adresse).
fn bench(rights: Value, refuses: &'static str) -> Bench {
    let host = TestHost::with_server_session();
    declares(
        &host,
        &[
            "music.library",
            "music.addOnTop",
            "music.libraryFavorites",
            "music.newTracksPlace",
        ],
    );
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, PLUGINS);
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/rights", 200, &rights.to_string());
    let sent = Rc::new(RefCell::new(Vec::new()));
    let log = sent.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let ok = |body: Value| Some(Ok(json_response(200, &body.to_string())));
        if request.method == HttpMethod::Get {
            return match path.as_str() {
                "/api/plugins/demo/pending" => ok(json!({ "items": [
                    { "operationId": "o1", "externalId": "x", "kind": "playlistAdd", "playlistId": ID, "position": 0,
                      "track": track("ext:demo:x"), "state": "pending", "createdAt": 1 }] })),
                path if path == format!("/api/music/playlists/{ID}") => {
                    let entry = json!({ "entryId": "e1", "position": 0, "track": track("jf:a") });
                    ok(json!({ "jellyfinId": ID, "name": "P", "trackCount": 1, "editable": true, "entries": [entry] }))
                }
                _ => None,
            };
        }
        let body = serde_json::from_slice(request.body.as_deref().unwrap_or(b"null")).unwrap_or(Value::Null);
        log.borrow_mut().push((request.method, path.clone(), body));
        if !refuses.is_empty() && path.starts_with(refuses) {
            return Some(Ok(json_response(500, "{}")));
        }
        if path.starts_with("/api/plugins/demo/") {
            return ok(json!({ "ok": true, "state": "pending", "operationId": "o2", "jellyfinId": null }));
        }
        ok(json!({ "ok": true, "jellyfinId": "eeee", "name": "Neuve", "entries": [] }))
    });
    let hearts = Rc::new(RefCell::new(Vec::new()));
    let told = hearts.clone();
    host.core().subscribe_typed(move |event| {
        if let Event::Octave(OctaveEvent::HeartChanged { key, on }) = event {
            told.borrow_mut().push((key.clone(), *on));
        }
    });
    Bench { host, sent, hearts }
}

fn free() -> Value {
    json!({ "acquire": true, "dailyLimit": 0, "remainingToday": null, "keepOffline": false, "resetsAt": null })
}

fn limited(left: i64) -> Value {
    json!({ "acquire": true, "dailyLimit": 5, "remainingToday": left, "keepOffline": false, "resetsAt": null })
}

impl Bench {
    fn octave(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("octave");
        let told = self.host.ask(intent);
        assert_eq!(told["status"], "ok", "{told}");
        self.host.settle();
        told["data"].clone()
    }

    fn add(&self, keys: &[&str], duplicates: Option<&str>) -> Value {
        let tracks: Vec<Value> = keys.iter().map(|key| track(key)).collect();
        let mut ask = json!({ "type": "playlistAdd", "playlistId": ID, "tracks": tracks });
        if let Some(choice) = duplicates {
            ask["duplicates"] = json!(choice);
        }
        self.octave(ask)
    }

    fn paths(&self) -> Vec<String> {
        self.sent.borrow().iter().map(|(_, path, _)| path.clone()).collect()
    }
}

#[test]
fn a_heart_is_seen_at_once_and_undone_by_a_refusal() {
    let bench = bench(free(), "/api/music/favorite");
    let told = bench.octave(json!({ "type": "trackLike", "track": track("jf:a"), "liked": true }));
    assert_eq!(
        (&told["done"], &told["refusal"]["reason"]),
        (&json!(false), &json!("failed"))
    );
    assert_eq!(
        *bench.hearts.borrow(),
        [("jf:a".to_owned(), true), ("jf:a".to_owned(), false)]
    );
}

#[test]
fn liking_from_elsewhere_counts_the_day_and_stops_at_its_limit() {
    let near = bench(limited(3), "");
    let like = json!({ "type": "trackLike", "track": track("ext:demo:y"), "liked": true });
    let told = near.octave(like.clone());
    assert_eq!(
        (&told["done"], &told["pending"], &told["left"]),
        (&json!(true), &json!(true), &json!(2))
    );
    let none = bench(limited(0), "");
    let told = none.octave(like);
    assert_eq!(told["refusal"], json!({ "reason": "quota", "dailyLimit": 5 }));
    assert!(none.paths().is_empty(), "refusé sans attendre le serveur");
    assert_eq!(none.hearts.borrow().last(), Some(&("ext:demo:y".to_owned(), false)));
}

#[test]
fn a_track_already_there_is_asked_about_first() {
    let bench = bench(free(), "");
    // Une entrée, et un ajout encore en attente.
    let asked = bench.add(&["jf:a", "jf:b", "ext:demo:x"], None);
    assert_eq!(
        (&asked["asks"], &asked["duplicates"], &asked["total"]),
        (&json!(true), &json!(2), &json!(3))
    );
    assert!(bench.paths().is_empty());
    let skipped = bench.add(&["jf:a", "jf:b", "ext:demo:x"], Some("skip"));
    assert_eq!((&skipped["added"], &skipped["waiting"]), (&json!(1), &json!(0)));
    let sent = bench.sent.borrow();
    assert_eq!(sent[0].2["itemIds"], json!(["b"]));
    assert_eq!(sent[0].2["position"], 0.0, "en tête : le serveur date l'ajout");
    assert_eq!(
        bench.host.platform.item("tentacle_octave_last_playlist").as_deref(),
        Some(ID)
    );
}

#[test]
fn everything_enters_in_order_the_library_at_once_the_rest_one_by_one() {
    let bench = bench(free(), "");
    let told = bench.add(&["ext:demo:y", "jf:b", "ext:demo:z", "jf:c"], None);
    assert_eq!(
        (&told["added"], &told["waiting"], &told["asks"]),
        (&json!(4), &json!(2), &json!(false))
    );
    let sent = bench.sent.borrow();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].2["itemIds"], json!(["b", "c"]));
    assert_eq!(
        (&sent[1].2["externalId"], &sent[1].2["position"]),
        (&json!("y"), &json!(2))
    );
    assert_eq!(
        (&sent[2].2["externalId"], &sent[2].2["position"]),
        (&json!("z"), &json!(3))
    );
}

#[test]
fn a_new_playlist_is_born_with_its_tracks() {
    let bench = bench(free(), "");
    let told = bench
        .octave(json!({ "type": "playlistCreate", "name": " Neuve ", "tracks": [track("jf:b"), track("ext:demo:y")] }));
    assert_eq!(
        (&told["playlistId"], &told["added"]["added"], &told["added"]["waiting"]),
        (&json!("eeee"), &json!(2), &json!(1))
    );
    let sent = bench.sent.borrow();
    assert_eq!(
        (&sent[0].2["name"], &sent[0].2["itemIds"]),
        (&json!("Neuve"), &json!(["b"]))
    );
    assert_eq!(sent[1].2["position"], 1);
}

#[test]
fn a_deleted_playlist_abandons_what_it_was_waiting_for() {
    let bench = bench(free(), "");
    assert_eq!(
        bench.octave(json!({ "type": "playlistDelete", "playlistId": ID })),
        json!(1)
    );
    let paths = bench.paths();
    assert_eq!(
        paths,
        [
            format!("/api/music/playlists/{ID}"),
            "/api/plugins/demo/pending/o1".to_owned()
        ]
    );
}

#[test]
fn a_favorite_from_elsewhere_is_kept_as_its_card() {
    let bench = bench(free(), "");
    let album = json!({ "key": "ext:demo:al", "title": "Album", "artists": [], "jellyfinId": null, "artworkUrl": null,
        "external": { "pluginId": "demo", "id": "al" }, "tracks": [track("ext:demo:y")], "description": "long",
        "artwork": null, "menu": false });
    let subject = json!({ "section": "albums", "item": album });
    bench.octave(json!({ "type": "shelfToggle", "subject": subject, "favorite": true }));
    let sent = bench.sent.borrow();
    let card = &sent[0].2["album"];
    assert_eq!(card["title"], "Album");
    for heavy in ["tracks", "description", "artwork", "menu"] {
        assert!(card.get(heavy).is_none(), "{heavy}");
    }
    assert_eq!(*bench.hearts.borrow(), [("ext:demo:al".to_owned(), true)]);
}

#[test]
fn the_menu_of_a_playlist_of_mine_and_of_an_album() {
    let bench = bench(free(), "");
    let menu = |subject: Value, place: Value| {
        let told = bench.octave(json!({ "type": "collectionMenu", "subject": subject, "place": place }));
        let groups = told["groups"].as_array().unwrap().iter();
        let ids: Vec<Vec<String>> = groups
            .map(|group| {
                group
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|action| action["id"].as_str().unwrap().to_owned())
                    .collect()
            })
            .collect();
        (told["favorite"].clone(), ids)
    };
    let mine = json!({ "section": "playlists", "item": { "kind": "library", "playlist": { "jellyfinId": ID, "editable": true,
        "isMember": false, "favorite": false } } });
    let (favorite, groups) = menu(mine, json!({ "ordered": true, "atTop": false, "canReorder": true }));
    assert_eq!(favorite, json!(false));
    assert_eq!(
        groups,
        [
            vec!["favorite"],
            vec!["moveTop", "reorder"],
            vec!["newTracksTop", "newTracksBottom"],
            vec!["edit", "duplicate"],
            vec!["delete"]
        ]
    );
    let album = json!({ "section": "albums", "item": { "jellyfinId": "al", "favorite": true } });
    assert_eq!(
        menu(album, json!({})),
        (json!(true), vec![vec!["unfavorite".to_owned()]])
    );
}

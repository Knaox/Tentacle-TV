//! L'accueil et la bibliothèque composés, un rangement : par la porte, contre un serveur de doublures.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::home::compose;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::rows::tests::declares;

fn track(key: &str, artwork: Value) -> Value {
    json!({ "key": key, "title": key, "artists": [{ "name": "Air" }], "artworkUrl": artwork, "availability": "library",
        "jellyfinId": key, "external": null })
}

fn playlist(id: &str, favorite: bool) -> Value {
    json!({ "jellyfinId": id, "name": id, "trackCount": 3, "artworkUrl": null, "favorite": favorite })
}

fn album(id: &str) -> Value {
    json!({ "key": format!("jf:{id}"), "jellyfinId": id, "title": id, "artists": [], "artworkUrl": null, "external": null })
}

fn shelves() -> Value {
    json!({
        "albums": [album("a9"), album("a1")], "artists": [],
        "playlists": [
            { "kind": "library", "playlist": playlist("p1", true) },
            { "kind": "external", "playlist": { "key": "ext:demo:x", "title": "X", "external": { "pluginId": "demo", "id": "x" } } },
        ],
        "order": { "albums": ["jf:a1"], "artists": [], "playlists": ["ext:demo:x", "jf:p1", "jf:p3", "jf:p2"] },
    })
}

#[test]
fn a_home_is_cut_and_named() {
    let covers = |urls: &[&str]| urls.iter().map(|url| track(url, json!(url))).collect::<Vec<_>>();
    let home = json!({
        "recentlyPlayed": covers(&["r"]), "recentlyAdded": [], "playlists": [],
        "mostPlayed": covers(&["1", "2", "3", "4", "5", "6"]),
        "forYou": {
            "mixes": [
                { "id": "artist:a", "kind": "artist", "artist": { "name": "Air" }, "artistNames": ["Air", "Justice", "Daft Punk", "Moby"],
                  "tracks": covers(&["a", "a", "b", "c", "d", "e"]) },
                { "id": "favorites", "kind": "favorites", "artist": null, "artistNames": ["Air"], "tracks": covers(&["a", "b", "c"]) },
            ],
            "recentAlbums": [], "recentArtists": [],
            "because": [{ "artist": { "key": "jf:x", "name": "Justice" }, "albums": [album("z")] }],
        },
    });
    let view = compose(home, Some(&shelves()));
    assert!(!view.empty);
    assert_eq!(view.last_artist.as_deref(), Some("Air"));
    assert_eq!(view.most_played.len(), 5);
    let urls = |at: usize| {
        view.mixes[at]
            .covers
            .iter()
            .map(|cover| cover.url.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(urls(0), ["a", "b", "c", "d"]);
    assert_eq!(urls(1), ["a"], "moins de quatre : la première seule");
    assert_eq!(view.mixes[0].artist.as_deref(), Some("Air"));
    assert_eq!(view.mixes[0].subtitle, "Air, Justice, Daft Punk");
    assert_eq!(view.mixes[1].artist, None);
    assert_eq!(view.mixes[1].context_id, "home:mix:favorites");
    assert_eq!(view.because[0].artist, "Justice");
    let favorites: Vec<&str> = view.favorites.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(favorites, ["ext:demo:x", "jf:p1"], "l'ordre personnel");
}

#[test]
fn an_empty_home_says_so_whatever_its_favorites() {
    let nothing = json!({ "recentlyPlayed": [], "recentlyAdded": [], "mostPlayed": [], "playlists": [] });
    let view = compose(nothing, Some(&shelves()));
    assert!(view.empty);
    assert_eq!(view.favorites.len(), 2);
    assert!(compose(Value::Null, None).empty);
}

struct Bench {
    host: TestHost,
    /// Les ordres reçus par le serveur.
    written: Rc<RefCell<Vec<Value>>>,
}

fn bench(capabilities: &[&str]) -> Bench {
    let host = TestHost::with_server_session();
    declares(&host, capabilities);
    let written = Rc::new(RefCell::new(Vec::new()));
    let log = written.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if request.method == HttpMethod::Put {
            log.borrow_mut()
                .push(serde_json::from_slice(request.body.as_deref()?).unwrap_or(Value::Null));
            return Some(Ok(json_response(200, "{}")));
        }
        let body = if path.starts_with("/api/music/albums") {
            if path.contains("cursor=2") {
                json!({ "items": [album("a1"), album("a4")], "cursor": null })
            } else {
                assert!(path.contains("sort=year"), "{path}");
                json!({ "items": [album("a1"), album("a2"), album("a2")], "cursor": "2" })
            }
        } else if path == "/api/music/playlists" {
            json!([
                playlist("p1", true),
                playlist("p2", false),
                playlist("p3", false),
                playlist("p4", false)
            ])
        } else if path.contains("shelves") {
            shelves()
        } else {
            return None;
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    Bench { host, written }
}

impl Bench {
    fn view(&self, fields: Value) -> Value {
        let mut intent = json!({ "domain": "octave", "type": "libraryView" });
        for (name, value) in fields.as_object().unwrap() {
            intent[name] = value.clone();
        }
        let told = self.host.ask(intent);
        assert_eq!(told["status"], "ok", "{told}");
        told["data"].clone()
    }
}

fn keys(section: &Value) -> Vec<&str> {
    section
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["key"].as_str().unwrap())
        .collect()
}

const ALL: [&str; 2] = ["music.library", "music.libraryFavorites"];

#[test]
fn albums_come_by_pages_their_favorites_once_at_the_top() {
    let bench = bench(&ALL);
    bench.host.platform.set_item("tentacle_octave_album_sort", "year");
    let first = bench.view(json!({ "tab": "albums" }));
    // « a9 », que l'ordre ne connaît pas encore, arrive en tête.
    assert_eq!(keys(&first["favorites"]), ["jf:a9", "jf:a1"]);
    assert_eq!(keys(&first["rest"]), ["jf:a2"], "ni deux fois, ni un favori redit");
    assert_eq!(first["favorites"][0]["kind"], "album");
    assert_eq!(first["favorites"][0]["album"]["title"], "a9");
    assert_eq!(
        first["ordered"],
        json!({ "favorites": true, "rest": false, "offline": false })
    );
    let next = bench.view(json!({ "tab": "albums", "sort": "year", "cursor": first["cursor"] }));
    assert_eq!(keys(&next["favorites"]), Vec::<&str>::new());
    assert_eq!(keys(&next["rest"]), ["jf:a4"]);
    assert_eq!(next["cursor"], Value::Null);
}

#[test]
fn a_playlist_moves_in_its_section_and_the_others_keep_their_place() {
    let bench = bench(&ALL);
    let view = bench.view(json!({ "tab": "playlists" }));
    assert_eq!(keys(&view["favorites"]), ["ext:demo:x", "jf:p1"]);
    assert_eq!(keys(&view["rest"]), ["jf:p4", "jf:p3", "jf:p2"]);
    assert_eq!(
        view["ordered"],
        json!({ "favorites": true, "rest": true, "offline": true })
    );
    let moved = bench
        .host
        .ask(json!({ "domain": "octave", "type": "shelfMove", "section": "playlists", "key": "jf:p2", "to": 0 }));
    assert_eq!(moved["status"], "ok", "{moved}");
    bench.host.settle();
    assert_eq!(
        bench.written.borrow()[0]["keys"],
        json!(["jf:p2", "jf:p4", "jf:p3", "ext:demo:x", "jf:p1"])
    );
    let gone = bench
        .host
        .ask(json!({ "domain": "octave", "type": "shelfMove", "section": "albums", "key": "jf:a2", "to": 0 }));
    assert_eq!(
        gone["status"], "refused",
        "un album qui n'est pas favori ne se range pas"
    );
}

#[test]
fn an_order_that_waits_is_shown_over_what_the_server_says() {
    let bench = bench(&ALL);
    bench.host.http.fail(
        HttpMethod::Put,
        "/api/music/library/order/playlists",
        crate::host::TransportError::Unreachable,
    );
    let write = json!({ "kind": "shelfOrder", "section": "playlists", "keys": ["jf:p1", "ext:demo:x"], "base": [] });
    let owner = {
        let view = bench.host.context().session.current().unwrap().view();
        crate::session::launch_mirror::owner(&view.server_url, &view.user_id)
    };
    let book = json!({ owner: [{ "target": "shelf:playlists", "write": write, "seq": 1, "deferred": true }] });
    bench
        .host
        .platform
        .set_item("tentacle_octave_order_outbox", &book.to_string());
    let view = bench.view(json!({ "tab": "playlists" }));
    assert_eq!(keys(&view["favorites"]), ["jf:p1", "ext:demo:x"]);
}

#[test]
fn a_server_without_favorites_shows_the_list_as_it_comes() {
    let bench = bench(&["music.library"]);
    let view = bench.view(json!({ "tab": "playlists" }));
    assert_eq!(keys(&view["favorites"]), Vec::<&str>::new());
    assert_eq!(keys(&view["rest"]), ["jf:p1", "jf:p2", "jf:p3", "jf:p4"]);
    assert_eq!(view["ordered"]["favorites"], false);
}

#[test]
fn offline_a_shelf_already_seen_opens_and_a_move_made_there_stays() {
    let bench = bench(&ALL);
    bench
        .host
        .ask(json!({ "domain": "octave", "type": "musicRows", "call": "playlists" }));
    bench
        .host
        .ask(json!({ "domain": "octave", "type": "musicRows", "call": "shelves" }));
    assert_eq!(
        keys(&bench.view(json!({ "tab": "playlists" }))["rest"]),
        ["jf:p4", "jf:p3", "jf:p2"]
    );
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    let shown = bench.view(json!({ "tab": "playlists" }));
    assert_eq!(
        keys(&shown["rest"]),
        ["jf:p4", "jf:p3", "jf:p2"],
        "sans réseau, comme en ligne"
    );
    let moved = bench
        .host
        .ask(json!({ "domain": "octave", "type": "shelfMove", "section": "playlists", "key": "jf:p2", "to": 0 }));
    assert_eq!(moved["status"], "ok", "{moved}");
    bench.host.settle();
    assert!(bench.written.borrow().is_empty(), "rien ne part sans réseau");
    assert_eq!(
        keys(&bench.view(json!({ "tab": "playlists" }))["rest"]),
        ["jf:p2", "jf:p4", "jf:p3"]
    );
}

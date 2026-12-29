//! Les pages d'Octave gardées : ce qui se garde, ce qui se montre sans réseau, ce qui part, et la base d'une app d'avant.

use serde_json::{Value, json};

use super::{Keeping, keeping_of, question_of};
use crate::freshness::pages_adopt::old_pages;
use crate::freshness::pages_shelf::{MAX_BYTES, MAX_PAGES, Shelved, to_drop};
use crate::host::testing::TestHost;
use crate::host::{HttpMethod, TransportError};

const DAY: i64 = 24 * 60 * 60 * 1_000;

fn octave(host: &TestHost, of_type: &str, call: Value) -> Value {
    let mut intent = json!({ "domain": "octave", "type": of_type });
    for (name, value) in call.as_object().unwrap() {
        intent[name] = value.clone();
    }
    host.ask(intent)
}

fn bench() -> TestHost {
    let host = TestHost::with_server_session();
    let config = json!({ "version": "1.61.0", "capabilities": ["music.library", "music.listOrder"] });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

fn offline(host: &TestHost, on: bool) {
    host.ask(json!({ "domain": "connectivity", "type": "setManual", "on": on }));
    host.settle();
}

fn title(key: &str) -> Value {
    json!({ "key": key, "title": key, "artists": [], "availability": "library", "jellyfinId": key.strip_prefix("jf:"),
        "external": null, "artworkUrl": "/api/music/artwork/a" })
}

fn pages(host: &TestHost) -> Vec<Value> {
    let told = host.ask(json!({ "domain": "freshness", "type": "pages", "build": "1" }));
    assert_eq!(told["status"], "ok", "{told}");
    told["data"].as_array().cloned().unwrap_or_default()
}

fn adopt(host: &TestHost, rows: &[String]) {
    let told = host.ask(json!({ "domain": "freshness", "type": "adoptPages", "rows": rows }));
    assert_eq!(told["status"], "ok", "{told}");
}

#[test]
fn a_page_seen_online_opens_offline_as_it_was() {
    let host = bench();
    let liked = json!({ "items": [title("jf:a")], "cursor": null, "total": 1 });
    host.http
        .json(HttpMethod::Get, "/api/music/liked?limit=50", 200, &liked.to_string());
    let ask = json!({ "call": "liked", "cursor": null, "limit": 50 });
    let online = octave(&host, "musicRows", ask.clone());
    assert_eq!(online["status"], "ok", "{online}");
    offline(&host, true);
    let asked = host.http.urls().len();
    // Le même appel, un champ vide de moins : c'est la même question.
    let again = octave(
        &host,
        "musicRows",
        json!({ "limit": 50, "call": "liked", "cursor": "" }),
    );
    assert_eq!(again["data"], online["data"], "la page de tout à l'heure");
    assert_eq!(host.http.urls().len(), asked, "rien ne part");
    // Jamais vue : un refus, aussitôt.
    let missing = octave(&host, "musicRows", json!({ "call": "album", "id": "x" }));
    assert_eq!(missing["code"], "unreachable", "{missing}");
}

#[test]
fn before_the_cut_is_known_a_page_already_seen_shows_instead_of_a_failure() {
    let host = bench();
    let list = json!([{ "jellyfinId": "p", "name": "P", "trackCount": 1 }]);
    host.http
        .json(HttpMethod::Get, "/api/music/playlists", 200, &list.to_string());
    octave(&host, "musicRows", json!({ "call": "playlists" }));
    host.http.handle(|request| {
        request
            .url
            .contains("/api/music/")
            .then_some(Err(TransportError::Unreachable))
    });
    let shown = octave(&host, "musicRows", json!({ "call": "playlists" }));
    assert_eq!(shown["data"][0]["name"], "P", "{shown}");
    let missing = octave(&host, "musicRows", json!({ "call": "artist", "id": "x" }));
    assert_eq!(missing["code"], "unreachable", "{missing}");
}

#[test]
fn an_answer_read_offline_never_replaces_the_one_of_the_server() {
    let host = bench();
    let list = json!([{ "jellyfinId": "p", "name": "P", "trackCount": 1 }]);
    host.http
        .json(HttpMethod::Get, "/api/music/playlists", 200, &list.to_string());
    octave(&host, "musicRows", json!({ "call": "playlists" }));
    assert_eq!(pages(&host).len(), 1);
    offline(&host, true);
    octave(&host, "music", json!({ "call": "playlists" }));
    offline(&host, false);
    let kept = pages(&host);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["data"][0]["name"], "P");
}

fn shelved(at: usize, call: Value, saved_at: i64, bytes: i64) -> Shelved {
    let mut intent = json!({ "domain": "octave", "type": "musicRows" });
    for (name, value) in call.as_object().unwrap() {
        intent[name] = value.clone();
    }
    Shelved {
        question: question_of(&intent),
        bytes,
        saved_at,
        used_at: at as i64,
    }
}

#[test]
fn a_page_ages_a_playlist_does_not() {
    let now = 400 * DAY;
    let old = now - 100 * DAY;
    let album = shelved(0, json!({ "call": "album", "id": "a" }), old, 10);
    let playlist = shelved(0, json!({ "call": "playlist", "id": "p" }), old, 10);
    let gone = album.question.clone();
    assert_eq!(to_drop(vec![album, playlist], now), [gone]);
    let search = json!({ "domain": "octave", "type": "extensionRows", "call": "search", "q": "x" });
    assert_eq!(keeping_of(&search), Some(Keeping::Days(3)));
    assert_eq!(keeping_of(&json!({ "domain": "octave", "type": "player" })), None);
}

#[test]
fn when_room_is_missing_playlists_leave_last() {
    let playlist = |at: usize| shelved(at, json!({ "call": "playlist", "id": format!("p{at}") }), 0, 10);
    let album = |at: usize| shelved(1_000 + at, json!({ "call": "album", "id": format!("a{at}") }), 0, 10);
    // Une playlist servie il y a longtemps passe devant l'album qu'on vient de fermer.
    let mut all: Vec<Shelved> = (0..MAX_PAGES).map(album).collect();
    all.push(playlist(0));
    assert_eq!(to_drop(all, 0), [album(0).question]);
    let heavy = shelved(5, json!({ "call": "album", "id": "big" }), 0, MAX_BYTES);
    let gone = heavy.question.clone();
    assert_eq!(to_drop(vec![heavy, playlist(1)], 0), [gone]);
}

/// Une ligne de `tentacle_octave_cache.db`, telle que la 1.50 l'écrivait.
fn row(owner: &str, key: Value, data: Value) -> String {
    let key = key.to_string();
    json!({ "id": format!("{owner}\n{key}"), "key": key, "owner": owner, "kind": "library", "data": data,
        "savedAt": 1_700_000_000_000_i64, "usedAt": 1_700_000_000_500_i64, "bytes": 10 })
    .to_string()
}

#[test]
fn every_key_of_the_former_base_finds_its_question() {
    let of = |key: Value| {
        let pages = old_pages(&row("https://s.test|u", key, json!({ "x": 1 })));
        pages.first().map(|page| page.intent.clone())
    };
    let rows = |call: Value| {
        let mut intent = json!({ "domain": "octave", "type": "musicRows" });
        for (name, value) in call.as_object().unwrap() {
            intent[name] = value.clone();
        }
        Some(intent)
    };
    assert_eq!(of(json!(["music", "home"])), rows(json!({ "call": "home" })));
    assert_eq!(
        of(json!(["music", "playlist", "p"])),
        rows(json!({ "call": "playlist", "id": "p" }))
    );
    assert_eq!(of(json!(["music", "shelves"])), rows(json!({ "call": "shelves" })));
    assert_eq!(
        of(json!(["music", "list-prefs", "playlist:p"])),
        Some(json!({ "domain": "octave", "type": "music", "call": "listPrefs", "key": "playlist:p" }))
    );
    assert_eq!(
        of(json!(["music", "external", "album", "ext:demo:yt:x"])),
        Some(json!({ "domain": "octave", "type": "extensionRows", "call": "album", "id": "yt:x" }))
    );
    // Une recherche dans la bibliothèque ne s'est jamais gardée ; une ligne abîmée ne retient pas les autres.
    assert_eq!(of(json!(["music", "search", "q", 20])), None);
    assert!(old_pages("pas du JSON").is_empty());
}

#[test]
fn a_list_read_page_by_page_is_taken_back_page_by_page() {
    let data = json!({ "pages": [{ "items": [], "cursor": "c1" }, { "items": [], "cursor": null }], "pageParams": ["", "c1"] });
    let pages = old_pages(&row(
        "https://s.test/|u",
        json!(["music", "albums", "recent", 60]),
        data,
    ));
    let asked: Vec<String> = pages.iter().map(|page| question_of(&page.intent)).collect();
    let first = json!({ "domain": "octave", "type": "musicRows", "call": "albums", "sort": "recent", "limit": 60 });
    let mut second = first.clone();
    second["cursor"] = json!("c1");
    assert_eq!(asked, [question_of(&first), question_of(&second)]);
    assert!(
        pages[0].intent["cursor"].is_null(),
        "la première page n'a pas de curseur"
    );
    assert_eq!(pages[0].owner, "https://s.test|u", "sans la barre finale");
}

#[test]
fn the_former_base_is_taken_back_and_opens_offline() {
    let host = bench();
    let view = host.context().session.current().unwrap().view();
    let owner = format!("{}|{}", view.server_url, view.user_id);
    let playlist = json!({ "jellyfinId": "p", "name": "Route", "entries": [{ "entryId": "e", "position": 0, "track": title("jf:a") }] });
    let rows = vec![
        row(&owner, json!(["music", "playlist", "p"]), playlist),
        row(
            "https://ailleurs.test|v",
            json!(["music", "home"]),
            json!({ "recentlyPlayed": [] }),
        ),
    ];
    adopt(&host, &rows);
    let mine = pages(&host);
    assert_eq!(mine.len(), 1, "les pages d'une autre séance restent à elle : {mine:?}");
    let track = &mine[0]["data"]["entries"][0]["track"];
    assert!(track["artwork"]["uri"].is_string(), "ses rangées sont prêtes : {track}");
    offline(&host, true);
    let shown = octave(&host, "musicRows", json!({ "call": "playlist", "id": "p" }));
    assert_eq!(shown["data"]["name"], "Route", "{shown}");
    // La reprendre une seconde fois ne change rien.
    offline(&host, false);
    adopt(&host, &rows);
    assert_eq!(pages(&host), mine);
}

/// Une app mise à jour ouvre ce que celle d'avant avait gardé : une LISTE revient avec tout ce qu'une rangée porte aujourd'hui,
/// une VUE composée par un autre build ne revient pas (il lui manquerait un champ, et l'écran tomberait).
#[test]
fn an_updated_app_never_reads_a_former_shape() {
    let host = bench();
    let context = host.context();
    let here = |build: &str| super::opened_by(&context, build.to_owned());
    let list = json!({ "domain": "octave", "type": "musicRows", "call": "playlist", "id": "p" });
    // Telle qu'une app d'avant l'avait gardée : ni pochette prête, ni lisibilité.
    let bare = json!({ "jellyfinId": "p", "name": "P", "artworkUrl": null, "entries": [{ "entryId": "e", "track": title("jf:a") }] });
    here("1.55.0 (1)");
    super::keep_answer(&context, &list, &bare.to_string());
    let track = |page: &Value| page["data"]["entries"][0]["track"].clone();
    let dressed = pages(&host);
    assert!(track(&dressed[0])["artwork"]["uri"].is_string(), "{dressed:?}");
    assert!(track(&dressed[0]).get("playability").is_some(), "{dressed:?}");
    // Une vue : rendue par son build, jamais par un autre, ni avant que l'app ait dit le sien.
    let view = json!({ "domain": "octave", "type": "someView" });
    assert_eq!(super::build_of(&context, &view), Some("1".to_owned()));
    here("1.55.0 (2)");
    assert_eq!(super::build_of(&context, &view), Some("1.55.0 (2)".to_owned()));
    assert_eq!(
        super::build_of(&context, &list),
        Some(String::new()),
        "une liste n'en dépend pas"
    );
    let fresh = bench();
    assert_eq!(super::build_of(&fresh.context(), &view), None);
}

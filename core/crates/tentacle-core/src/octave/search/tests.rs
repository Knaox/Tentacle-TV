//! La recherche d'Octave par la porte, sur un faux serveur et une fausse extension.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::rows::tests::{album, declares, library, octave, track};

pub(super) type Told = Rc<RefCell<Vec<Value>>>;

/// Les évènements d'Octave de ce type, dans l'ordre.
pub(super) fn heard(host: &TestHost, kind: &'static str) -> Told {
    let told: Told = Rc::default();
    let into = told.clone();
    host.context().events.watch(move |event| {
        let event = serde_json::to_value(event).unwrap();
        if event["domain"] == "octave" && event["type"] == kind {
            into.borrow_mut().push(event);
        }
    });
    told
}

pub(super) fn ask(host: &TestHost, intent: Value) -> Value {
    let mut full = json!({ "domain": "octave" });
    for (name, value) in intent.as_object().unwrap() {
        full[name] = value.clone();
    }
    let told = host.ask(full);
    assert_eq!(told["status"], "ok", "{told}");
    told["data"].clone()
}

fn search(host: &TestHost, q: &str, filter: &str) -> Value {
    ask(
        host,
        json!({ "type": "searchView", "q": q, "filter": filter, "lang": "fr" }),
    )
}

pub(super) fn keys(list: &Value) -> Vec<String> {
    let list = list.as_array().expect("une liste").iter();
    list.map(|item| item["key"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn library_answers(host: &TestHost, tracks: &[&str]) {
    let tracks: Vec<Value> = tracks.iter().map(|key| track(key, json!({}))).collect();
    let answer = json!({ "query": "x", "tracks": tracks, "albums": [], "artists": [], "playlists": [], "tookMs": 1 });
    host.http
        .json(HttpMethod::Get, "/api/music/search", 200, &answer.to_string());
}

fn page(tracks: &[&str], cursor: Option<&str>, provisional: bool) -> Value {
    let tracks: Vec<Value> = tracks.iter().map(|key| track(key, json!({}))).collect();
    json!({ "query": "x", "complete": cursor.is_none(), "cursor": cursor, "replace": true, "provisional": provisional,
        "tracks": tracks, "albums": [], "artists": [] })
}

/// L'extension rend ces pages, dans l'ordre des curseurs ; sa première arrive après `delay` ms.
fn extension_answers(host: &TestHost, pages: Vec<Value>) {
    host.http.handle(move |request| {
        let url = path_and_query(&request.url);
        if !url.starts_with("/api/plugins/demo/search") {
            return None;
        }
        let at = url
            .split("cursor=")
            .nth(1)
            .and_then(|rest| rest.split('&').next()?.parse::<usize>().ok());
        Some(Ok(json_response(200, &pages[at.unwrap_or(0)].to_string())))
    });
}

fn last(told: &Told) -> Value {
    told.borrow().last().expect("une vue")["view"].clone()
}

#[test]
fn results_come_together_and_a_shown_row_never_moves() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    library_answers(&host, &["jf:1"]);
    extension_answers(
        &host,
        vec![
            page(&["ext:demo:provisoire"], Some("1"), true),
            page(&["ext:demo:a", "ext:demo:b"], Some("2"), false),
            page(&["ext:demo:c", "ext:demo:b", "ext:demo:a"], None, false),
        ],
    );
    let views = heard(&host, "searchChanged");
    let first = search(&host, "  Air ", "all");
    assert_eq!((&first["shown"], &first["q"]), (&json!(false), &json!("Air")));
    host.settle();
    for event in views.borrow().iter() {
        assert!(
            !keys(&event["view"]["tracks"]).contains(&"ext:demo:provisoire".to_owned()),
            "{event}"
        );
    }
    let view = last(&views);
    assert_eq!(
        keys(&view["tracks"]),
        ["jf:1", "ext:demo:a", "ext:demo:b", "ext:demo:c"]
    );
    assert_eq!(
        (&view["externalPending"], &view["empty"]),
        (&json!(false), &json!(false))
    );
    assert_eq!(view["contextId"], "search:Air");
    // Rouverte aussitôt : la même, sans rien redemander.
    let asked = host.http.requests().len();
    let again = search(&host, "Air", "all");
    host.settle();
    assert_eq!(
        (again["revision"].clone(), host.http.requests().len()),
        (view["revision"].clone(), asked)
    );
}

#[test]
fn covers_are_waited_for_but_not_for_long() {
    let host = TestHost::with_server_session();
    declares(&host, &["music.library"]);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
    let row = track("jf:1", json!({ "artworkUrl": "/cover" }));
    let answer = json!({ "query": "x", "tracks": [row], "albums": [], "artists": [], "playlists": [] });
    host.http
        .json(HttpMethod::Get, "/api/music/search", 200, &answer.to_string());
    let (views, covers) = (heard(&host, "searchChanged"), heard(&host, "searchArtwork"));
    search(&host, "air", "all");
    host.settle();
    let wanted = covers.borrow()[0].clone();
    assert_eq!(
        (&wanted["section"], &wanted["urls"]),
        (&json!("library"), &json!(["/cover"]))
    );
    assert!(views.borrow().is_empty(), "rien avant les images");
    ask(
        &host,
        json!({ "type": "searchArtReady", "run": wanted["run"], "section": "library" }),
    );
    assert_eq!(last(&views)["shown"], true);
    // Une autre, dont l'écran ne dit rien : le budget passe.
    search(&host, "beck", "all");
    host.advance(200);
    assert_eq!(views.borrow().len(), 1);
    host.advance(100);
    assert_eq!(last(&views)["q"], "beck");
}

#[test]
fn a_slow_extension_keeps_its_place_and_an_unknown_title_is_said_only_at_the_end() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    library_answers(&host, &[]);
    host.http.handle(|request| {
        path_and_query(&request.url)
            .starts_with("/api/plugins/demo/search")
            .then_some(Err(crate::host::TransportError::Timeout))
    });
    let views = heard(&host, "searchChanged");
    search(&host, "introuvable", "all");
    host.settle();
    host.advance(2_000);
    let view = last(&views);
    // L'extension a échoué : rien de plus ne viendra.
    assert_eq!(
        (&view["shown"], &view["empty"], &view["externalPending"]),
        (&json!(true), &json!(true), &json!(false))
    );
}

#[test]
fn what_the_library_has_takes_the_place_of_what_comes_from_elsewhere() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    library(&host);
    library_answers(&host, &[]);
    let mut found = page(&["ext:demo:a", "ext:demo:b"], None, false);
    found["albums"] = json!([album("ext:demo:al"), album("ext:demo:part")]);
    found["top"] =
        json!({ "kind": "album", "album": album("ext:demo:part"), "tracks": [track("ext:demo:a", json!({}))] });
    extension_answers(&host, vec![found]);
    let views = heard(&host, "searchChanged");
    search(&host, "air", "all");
    host.settle();
    let view = last(&views);
    assert_eq!(keys(&view["tracks"]), ["jf:a", "ext:demo:b"]);
    assert_eq!(
        (&view["albums"][0]["key"], &view["albums"][0]["ownership"]),
        (&json!("jf:al"), &json!("full"))
    );
    assert_eq!(view["top"]["item"]["ownership"], "partial");
    assert_eq!(view["top"]["plays"], json!({ "kind": "album", "id": "ext:demo:part" }));
    assert_eq!(
        (&view["contextId"], &view["top"]["contextId"]),
        (&json!("search:air:side"), &json!("search:air:top"))
    );
}

#[test]
fn one_kind_alone_is_the_list_already_shown_when_the_extension_does_not_serve_it() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    let library: Vec<String> = (0..12).map(|at| format!("jf:{at}")).collect();
    library_answers(&host, &library.iter().map(String::as_str).collect::<Vec<_>>());
    extension_answers(&host, vec![page(&["ext:demo:a"], None, false)]);
    let views = heard(&host, "searchChanged");
    search(&host, "air", "all");
    host.settle();
    let all = last(&views);
    assert_eq!(
        (all["tracks"].as_array().unwrap().len(), &all["moreTracks"]),
        (8, &json!(true))
    );
    search(&host, "air", "tracks");
    host.settle();
    let only = search(&host, "air", "tracks");
    assert_eq!(
        (only["tracks"].as_array().unwrap().len(), &only["pending"]),
        (13, &json!(false))
    );
    assert_eq!(
        (&only["contextId"], &only["albums"]),
        (&json!("search:air:tracks"), &json!([]))
    );
}

#[test]
fn a_shared_link_becomes_the_search_of_its_title() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.sharedLinks"]);
    host.http.json(
        HttpMethod::Get,
        "/api/music/links/track",
        200,
        r#"{ "source": "shazam", "title": "Kiss the Rain", "artist": "Billie Myers", "query": "Kiss the Rain Billie Myers" }"#,
    );
    let views = heard(&host, "searchChanged");
    let link = "https://www.shazam.com/track/20066955/kiss-the-rain";
    assert_eq!(search(&host, link, "all")["link"], "reading");
    host.settle();
    assert_eq!(last(&views)["named"], "Kiss the Rain Billie Myers");
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/music/search"),
        0,
        "le lien ne se cherche pas"
    );
    let home = ask(&host, json!({ "type": "searchHome", "arrival": 1 }));
    assert_eq!(home["recents"], json!(["Kiss the Rain Billie Myers"]));
    // Un lien court que personne ne sait lire.
    host.http.json(HttpMethod::Get, "/api/music/links/track", 404, "{}");
    search(&host, "https://shz.am/t1", "all");
    host.settle();
    assert_eq!(
        (&last(&views)["link"], &last(&views)["named"]),
        (&json!("failed"), &Value::Null)
    );
}

#[test]
fn a_title_shared_to_the_closed_app_waits_for_the_session() {
    let named =
        r#"{ "source": "shazam", "title": "Lemon", "artist": "Kenshi Yonezu", "query": "Lemon Kenshi Yonezu" }"#;
    let views: RefCell<Option<Told>> = RefCell::default();
    let host = TestHost::with_server_session_prepared(|host| {
        host.http.json(HttpMethod::Get, "/api/music/links/track", 200, named);
        *views.borrow_mut() = Some(heard(host, "searchChanged"));
        // La page du lien est déjà montée : la séance n'est pas encore relue.
        let asked = search(host, "https://www.shazam.com/track/1/autre-nom", "all");
        assert_eq!(asked["link"], "reading");
    });
    octave(&host, &["music.library", "music.sharedLinks", "music.searchHistory"]);
    host.advance(1_000);
    let views = views.into_inner().unwrap();
    assert_eq!(
        last(&views)["named"],
        "Lemon Kenshi Yonezu",
        "le titre du serveur, pas celui de l'adresse"
    );
    let home = ask(&host, json!({ "type": "searchHome", "arrival": 1 }));
    assert_eq!(home["recents"], json!(["Lemon Kenshi Yonezu"]));
}

#[test]
fn typing_filters_at_once_and_asks_only_when_it_pauses() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library"]);
    let answer =
        json!({ "tracks": [], "albums": [], "artists": [{ "key": "jf:q", "name": "Queen" }], "playlists": [] });
    host.http
        .json(HttpMethod::Get, "/api/music/search", 200, &answer.to_string());
    ask(&host, json!({ "type": "searchRemember", "text": "queen live" }));
    let more = heard(&host, "searchSuggested");
    let type_in = |draft: &str| ask(&host, json!({ "type": "searchSuggest", "draft": draft }));
    let texts = |told: &Value| -> Vec<String> {
        let list = told["suggestions"].as_array().unwrap().iter();
        list.map(|one| one["text"].as_str().unwrap().to_owned()).collect()
    };
    for draft in ["q", "qu", "que"] {
        assert_eq!(texts(&type_in(draft)), ["queen live"]);
    }
    host.advance(200);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/music/search"),
        1,
        "une rafale, une demande"
    );
    assert_eq!(texts(&more.borrow().last().unwrap()["told"]), ["queen live", "Queen"]);
    // La lettre suivante filtre ce qu'on sait, sans attendre.
    assert_eq!(texts(&type_in("quee")), ["queen live", "Queen"]);
    assert_eq!(texts(&type_in("quez")), Vec::<String>::new());
    assert_eq!(type_in(" https://shz.am/t1 ")["link"], true);
}

//! La radio d'une recherche, par la porte : une extension de doublure sert ses pages, le lecteur les enfile.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::extension::tests::{ask, host_with_extension};

fn track(id: &str) -> Value {
    json!({ "key": format!("ext:demo:{id}"), "jellyfinId": null, "external": { "pluginId": "demo", "id": id },
        "title": id, "artists": [], "durationMs": 100_000, "availability": "remote" })
}

/// Les pages demandées, dans l'ordre : le jeton, ou « première ».
type Pages = Rc<RefCell<Vec<String>>>;

/// Une extension dont la radio a trois pages de quatre titres, puis se répète.
fn radio_host() -> (TestHost, Pages) {
    let host = host_with_extension();
    let asked = Pages::default();
    let pages = asked.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if request.method == HttpMethod::Get && path.starts_with("/api/plugins/demo/music/radio/") {
            let cursor = path.split_once("cursor=").map_or("première", |(_, cursor)| cursor);
            pages.borrow_mut().push(cursor.to_owned());
            let first = match cursor {
                "première" => 0,
                "p2" => 4,
                "p3" => 8,
                _ => 0,
            };
            let tracks: Vec<Value> = (first..first + 4).map(|n| track(&format!("r{n}"))).collect();
            let next = match cursor {
                "première" => "p2",
                "p2" => "p3",
                _ => "p4",
            };
            return Some(Ok(json_response(
                200,
                &json!({ "tracks": tracks, "cursor": next }).to_string(),
            )));
        }
        if path.starts_with("/api/plugins/demo/music/") {
            let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
            let id = body["ids"][0].as_str().unwrap_or("?");
            let source = json!({ "sources": [{ "externalId": id, "source": { "trackKey": format!("ext:demo:{id}"), "url": format!("/flux/{id}"), "origin": "plugin" } }] });
            return Some(Ok(json_response(200, &source.to_string())));
        }
        None
    });
    (host, asked)
}

fn attach(host: &TestHost, scope: &str) {
    ask(
        host,
        json!({ "event": { "type": "attach", "absoluteSources": true, "scope": scope } }),
        "playerNews",
    );
}

fn play(host: &TestHost, context: &str) {
    ask(
        host,
        json!({ "do": "playList", "tracks": [track("choisi"), track("homonyme")], "index": 0, "contextId": context }),
        "player",
    );
    host.settle();
}

fn sound(host: &TestHost, id: &str) {
    let state = json!({ "status": "playing", "trackKey": format!("ext:demo:{id}"), "positionMs": 1_000 });
    ask(
        host,
        json!({ "event": { "type": "state", "state": state } }),
        "playerNews",
    );
    host.settle();
}

fn queued(host: &TestHost) -> Vec<String> {
    let live = ask(host, json!({}), "liveQueue");
    let items = live["queue"]["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item["track"]["title"].as_str().unwrap_or("?").to_owned())
        .collect()
}

#[test]
fn the_radio_of_a_searched_track_follows_it_after_its_first_sound() {
    let (host, asked) = radio_host();
    attach(&host, "app");
    play(&host, "search:choisi");
    assert!(
        asked.borrow().is_empty(),
        "rien ne dispute au titre touché son ouverture"
    );
    sound(&host, "choisi");
    // Quatre titres à venir : la page suivante s'ajoute aussitôt, puis il en reste assez.
    assert_eq!(*asked.borrow(), ["première", "p2"]);
    assert_eq!(
        queued(&host),
        ["choisi", "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7"],
        "l'homonyme n'est plus là"
    );
    sound(&host, "choisi");
    assert_eq!(asked.borrow().len(), 2, "une seule fois par titre");
}

#[test]
fn an_album_keeps_its_list_and_the_desktop_its_queue() {
    for (scope, context) in [("app", "album:a"), ("mode", "search:choisi")] {
        let (host, asked) = radio_host();
        attach(&host, scope);
        play(&host, context);
        sound(&host, "choisi");
        assert!(asked.borrow().is_empty());
        assert_eq!(queued(&host), ["choisi", "homonyme"]);
    }
}

#[test]
fn a_radio_that_repeats_itself_stops_asking() {
    let (host, asked) = radio_host();
    attach(&host, "app");
    play(&host, "search:choisi");
    sound(&host, "choisi");
    for _ in 0..12 {
        ask(&host, json!({ "do": "next" }), "player");
        host.settle();
    }
    let calls = asked.borrow().len();
    // Les trois pages neuves, puis au plus trois qui ne disent rien de neuf.
    assert_eq!(&asked.borrow()[..3], ["première", "p2", "p3"]);
    assert!((4..=6).contains(&calls), "{calls} demandes");
    assert_eq!(queued(&host).len(), 13);
}

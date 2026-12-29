//! Le sondage : une fois par titre, trois tours au plus, et la file le sait.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use super::read_states;
use crate::door::Event;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::door::OctaveEvent;

const PLUGINS: &str = r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true,
    "music": { "search": "/search", "resolve": "/resolve", "playability": "/playability" } }]"#;

fn with_plugins(plugins: &'static str) -> TestHost {
    let host = TestHost::with_server_session();
    crate::octave::rows::tests::declares(&host, &["music.library"]);
    host.http.handle(move |request| {
        (path_and_query(&request.url) == "/api/plugins/active").then(|| Ok(json_response(200, plugins)))
    });
    host
}

fn learned(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe_typed(move |event| {
        if let Event::Octave(OctaveEvent::PlayabilityLearned { states, .. }) = event {
            sink.borrow_mut().push(serde_json::to_value(states).unwrap());
        }
    });
    heard
}

fn probe(host: &TestHost, keys: &[&str]) {
    let told = host.ask(json!({ "domain": "octave", "type": "probePlayability", "keys": keys }));
    assert_eq!(told["status"], "ok", "{told}");
    host.settle();
}

#[test]
fn what_the_probe_learns_reaches_the_rows_and_the_queue() {
    let host = with_plugins(PLUGINS);
    host.http.json(
        HttpMethod::Post,
        "/api/plugins/demo/playability",
        200,
        r#"{ "states": { "a": { "playable": "no", "reason": "region" }, "b": { "playable": "yes" } } }"#,
    );
    let heard = learned(&host);
    let tracks: Vec<Value> = ["a", "b"].map(outside).to_vec();
    let play = json!({ "domain": "octave", "type": "player", "do": "playList", "tracks": tracks, "index": 1, "contextId": null });
    host.ask(play);
    probe(&host, &["ext:demo:a", "ext:demo:b", "jf:1", "ext:autre:c"]);
    assert_eq!(
        *heard.borrow(),
        [json!([
            { "key": "ext:demo:a", "playability": { "state": "unplayable", "reason": "region", "greyed": true } },
            { "key": "ext:demo:b", "playability": { "state": "playable", "reason": null, "greyed": false } },
        ])]
    );
    let rows = host.ask(json!({ "domain": "octave", "type": "queueRows" }));
    let greyed = |key: &str| {
        let all = ["user", "context", "suggested"].into_iter();
        let mut all = all.flat_map(|part| rows["data"][part].as_array().cloned().unwrap_or_default());
        all.find(|row| row["key"] == key).map(|row| row["unavailable"].clone())
    };
    assert_ne!(greyed("ext:demo:a"), Some(json!(false)), "{rows}");
    // Déjà sus : rien ne repart.
    probe(&host, &["ext:demo:a", "ext:demo:b"]);
    assert_eq!(host.http.count(HttpMethod::Post, "/api/plugins/demo/playability"), 1);
}

fn outside(id: &str) -> Value {
    json!({ "key": format!("ext:demo:{id}"), "jellyfinId": null, "external": { "pluginId": "demo", "id": id },
        "title": id, "artists": [], "availability": "remote", "playable": "unknown" })
}

#[test]
fn an_extension_that_needs_time_is_asked_three_times_at_most_and_only_for_the_unknown() {
    let host = with_plugins(PLUGINS);
    let asked: Rc<RefCell<Vec<Value>>> = Rc::default();
    let (sink, tour) = (asked.clone(), Cell::new(0));
    host.http.handle(move |request| {
        if path_and_query(&request.url) != "/api/plugins/demo/playability" {
            return None;
        }
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
        sink.borrow_mut().push(body["ids"].clone());
        tour.set(tour.get() + 1);
        let states = if tour.get() == 1 {
            r#"{ "a": { "playable": "yes" } }"#
        } else {
            "{}"
        };
        Some(Ok(json_response(
            200,
            &format!(r#"{{ "states": {states}, "retryAfterMs": 500 }}"#),
        )))
    });
    probe(&host, &["ext:demo:a", "ext:demo:b"]);
    // Une autre liste montre le même titre pendant ce temps.
    probe(&host, &["ext:demo:b"]);
    host.advance(60_000);
    assert_eq!(*asked.borrow(), [json!(["a", "b"]), json!(["b"]), json!(["b"])]);
}

#[test]
fn an_extension_without_the_route_is_never_asked() {
    let host = with_plugins(
        r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": { "search": "/s", "resolve": "/r" } }]"#,
    );
    let before = host.http.requests().len();
    probe(&host, &["ext:demo:a"]);
    let posted = host.http.requests()[before..]
        .iter()
        .filter(|request| request.method == HttpMethod::Post)
        .count();
    assert_eq!(posted, 0);
}

#[test]
fn an_answer_is_read_with_care() {
    let raw = json!({ "states": {
        "a": { "playable": "no", "reason": "demain" }, "b": { "playable": "peut-être" }, "c": null, "d": { "playable": "unknown" },
    }, "retryAfterMs": 60_000 });
    let (states, retry) = read_states(&raw, "demo");
    let told: Vec<(&str, &str, Option<&str>)> = states
        .iter()
        .map(|(key, patch)| (key.as_str(), patch.playable.as_str(), patch.reason.as_deref()))
        .collect();
    assert_eq!(
        told,
        [("ext:demo:a", "no", Some("noStream")), ("ext:demo:d", "unknown", None)]
    );
    assert_eq!(retry, Some(10_000.0));
    assert_eq!(read_states(&json!({ "retryAfterMs": -1 }), "demo"), (vec![], None));
}

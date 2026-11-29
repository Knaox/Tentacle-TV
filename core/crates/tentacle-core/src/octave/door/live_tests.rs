//! La file VIVANTE : le cœur la garde, un geste n'envoie plus que lui-même.

use std::cell::RefCell;
use std::rc::Rc;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::octave::parity_kit::{as_map, expand_in, queue_digest};
use crate::octave::playability::PlayabilityPatch;
use crate::octave::queue::{QueueState, QueueUids, RepeatMode};
use crate::octave::state::OctaveState;
use crate::parity;

fn track(id: &str) -> Value {
    json!({ "key": format!("jf:{id}"), "jellyfinId": id, "title": id, "artists": [], "durationMs": 60_000 })
}

fn gesture(host: &TestHost, gesture: Value) -> Value {
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": gesture }))["data"].clone()
}

#[test]
fn the_core_keeps_the_queue_between_two_gestures() {
    let host = TestHost::new();
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));

    let launched = gesture(
        &host,
        json!({ "type": "launch", "tracks": [track("a"), track("b"), track("c")], "startIndex": 1, "contextId": "album:x" }),
    );
    assert_eq!(
        (launched["changed"].clone(), launched["revision"].clone()),
        (json!(true), json!(1))
    );
    assert_eq!(launched["current"]["key"], "jf:b");
    assert_eq!(launched["view"]["contextQueue"], json!(["q3"]));
    // Le geste suivant ne renvoie PAS la file : le cœur l'a.
    let next = gesture(&host, json!({ "type": "playNext", "tracks": [track("x")] }));
    assert_eq!(next["view"]["userQueue"], json!(["q4"]));
    assert_eq!(next["added"], 1);
    let same = gesture(&host, json!({ "type": "remove", "uid": "absent" }));
    assert_eq!(
        (
            same["changed"].clone(),
            same["outcome"].clone(),
            same["revision"].clone()
        ),
        (json!(false), json!("unchanged"), json!(2))
    );
    let moved = gesture(&host, json!({ "type": "advance", "auto": true }));
    assert_eq!(
        (moved["outcome"].clone(), moved["current"]["key"].clone()),
        (json!("moved"), json!("jf:x"))
    );

    let snapshot = host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"].clone();
    assert_eq!(snapshot["revision"], 3);
    assert_eq!(snapshot["queue"]["items"].as_array().unwrap().len(), 4);
    assert_eq!(snapshot["queue"]["contextId"], "album:x");
    // Chaque changement est dit, pas les gestes sans effet.
    let revisions: Vec<Value> = events
        .borrow()
        .iter()
        .filter(|event| event["type"] == "queueChanged")
        .map(|event| event["revision"].clone())
        .collect();
    assert_eq!(revisions, [json!(1), json!(2), json!(3)]);
    assert_eq!(events.borrow()[0]["domain"], "octave");
}

#[test]
fn a_learned_state_makes_the_queue_skip_a_track_and_a_kept_copy_plays() {
    let host = TestHost::new();
    let ext = |id: &str| json!({ "key": format!("ext:demo:{id}"), "title": id, "artists": [] });
    gesture(
        &host,
        json!({ "type": "launch", "tracks": [ext("1"), ext("2"), ext("3")], "startIndex": 0 }),
    );
    let learned = host.ask(json!({ "domain": "octave", "type": "livePlayability", "learned": [{ "key": "ext:demo:2", "playable": "no", "reason": "region" }, { "key": "ext:demo:9", "playable": "unknown" }] }));
    assert_eq!(learned["data"]["changed"], json!(["ext:demo:2"]));
    assert_eq!(
        gesture(&host, json!({ "type": "advance", "auto": true }))["current"]["key"],
        "ext:demo:3",
        "le titre appris illisible est sauté"
    );
    // Gardé sur l'appareil : il se lit, quoi que sa source en dise.
    host.ask(json!({ "domain": "octave", "type": "livePlayability", "kept": ["ext:demo:2"] }));
    let back = gesture(&host, json!({ "type": "previous", "positionMs": 0 }));
    assert_eq!(back["current"]["key"], "ext:demo:2");
    let again = host.ask(json!({ "domain": "octave", "type": "livePlayability", "learned": [{ "key": "ext:demo:2", "playable": "no", "reason": "region" }] }));
    assert_eq!(
        again["data"]["changed"],
        json!([]),
        "redit à l'identique : rien ne change"
    );
}

#[test]
fn a_kept_session_comes_back_paused_and_only_if_nothing_plays() {
    let first = TestHost::new();
    gesture(
        &first,
        json!({ "type": "launch", "tracks": [track("a"), track("b")], "startIndex": 1, "contextId": "playlist:p" }),
    );
    let saved = first
        .ask(json!({ "domain": "octave", "type": "liveSave", "hasCurrent": true, "positionMs": 12_345.6 }))["data"]
        .clone();
    assert_eq!(
        (saved["cursor"].clone(), saved["positionMs"].clone()),
        (json!(1), json!(12_346))
    );

    // Un autre lancement de l'application : un cœur neuf.
    let second = TestHost::new();
    let restored = second.ask(json!({ "domain": "octave", "type": "liveRestore", "saved": saved }))["data"].clone();
    assert_eq!(
        (restored["restored"].clone(), restored["restoredAtMs"].clone()),
        (json!(true), json!(12_346))
    );
    assert_eq!(restored["current"]["key"], "jf:b");
    assert_eq!(
        second.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["queue"]["items"][0]["uid"],
        "r1"
    );
    // Ajouter à la file ne touche pas la reprise.
    gesture(&second, json!({ "type": "enqueue", "tracks": [track("z")] }));
    assert_eq!(
        second.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["restoredAtMs"],
        12_346
    );
    let state = second.ask(json!({ "domain": "octave", "type": "playerState" }))["data"].clone();
    assert_eq!(
        (
            state["snapshot"]["phase"].clone(),
            state["position"]["positionMs"].clone()
        ),
        (json!("paused"), json!(12_346.0))
    );
    // Quelque chose joue déjà : la reprise ne s'impose pas.
    let late = second.ask(json!({ "domain": "octave", "type": "liveRestore", "saved": saved }))["data"].clone();
    assert_eq!(late["restored"], false);
    let unreadable =
        TestHost::new().ask(json!({ "domain": "octave", "type": "liveRestore", "saved": { "v": 2 } }))["data"].clone();
    assert_eq!(
        (unreadable["restored"].clone(), unreadable["current"].clone()),
        (json!(false), Value::Null)
    );
}

#[test]
fn stopping_empties_the_queue_and_keeps_shuffle_and_repeat() {
    let host = TestHost::new();
    gesture(
        &host,
        json!({ "type": "launch", "tracks": [track("a"), track("b")], "startIndex": 0 }),
    );
    gesture(&host, json!({ "type": "setShuffle", "on": true }));
    gesture(&host, json!({ "type": "cycleRepeat" }));
    let cleared = host.ask(json!({ "domain": "octave", "type": "liveClear" }))["data"].clone();
    assert_eq!(
        (cleared["current"].clone(), cleared["view"]["currentUid"].clone()),
        (Value::Null, Value::Null)
    );
    let queue = host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["queue"].clone();
    assert_eq!(
        queue,
        json!({ "items": [], "original": [], "cursor": -1, "shuffle": true, "repeat": "all", "contextId": null })
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    uid_seq: u64,
    random: Vec<f64>,
    learned: Vec<(String, PlayabilityPatch)>,
    kept: Vec<String>,
    start: Value,
    gestures: Vec<Value>,
}

#[derive(Deserialize)]
struct Expected {
    created: String,
    steps: Vec<String>,
}

/// Les suites de gestes de la parité (`queue.cases.json`), rejouées par la
/// file VIVANTE : l'état du cœur rend ce que rendait le TypeScript.
#[test]
fn the_living_queue_replays_the_typescript_cases() {
    let cases = parity::load::<Scenario, Expected>("octave/queue.cases.json");
    let mut steps_checked = 0;
    for case in cases {
        let name = &case.name;
        let host = TestHost::new();
        let context = host.context();
        let mut start = case.input.start;
        expand_in(&mut start);
        let options = &start["options"];
        context.with_state(|octave: &mut OctaveState| {
            octave.uids = QueueUids {
                queue: case.input.uid_seq,
                revive: 0,
            };
            octave.book.announce(as_map(case.input.learned));
            octave.book.set_kept(case.input.kept);
            octave.scripted_draws = Some((case.input.random, 0));
            // Les réglages du départ : ce qu'un nouveau contexte garde de la file d'avant.
            octave.queue = QueueState {
                shuffle: options["shuffle"] == true,
                repeat: serde_json::from_value::<RepeatMode>(options["repeat"].clone()).unwrap_or_default(),
                ..QueueState::empty()
            };
        });
        gesture(
            &host,
            json!({ "type": "launch", "tracks": start["tracks"], "startIndex": start["startIndex"], "contextId": options.get("contextId") }),
        );
        let digest = || context.read_state(|octave: &OctaveState| queue_digest(&octave.queue, &octave.book));
        assert_eq!(digest(), case.expected.created, "naissance — {name}");
        for (index, (mut raw, expected)) in case.input.gestures.into_iter().zip(&case.expected.steps).enumerate() {
            expand_in(&mut raw);
            let told = gesture(&host, raw.clone());
            let got = format!("{} {}", told["outcome"].as_str().unwrap_or("?"), digest());
            assert_eq!(&got, expected, "geste n° {index} ({raw}) — {name}");
            steps_checked += 1;
        }
    }
    assert!(steps_checked >= 2_000, "trop peu de gestes comparés : {steps_checked}");
}

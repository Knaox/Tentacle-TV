//! La parité de la machine de l'aperçu, PAR LA PORTE : chaque suite
//! d'évènements de `core/parity/discovery/previewReduce.cases.json` est
//! rejouée, et chaque pas (l'état et ses lectures) vaut ce que rend le
//! TypeScript.

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::parity;

#[test]
fn the_preview_machine_matches_the_typescript_rule_step_by_step() {
    let cases = parity::load::<Value, Value>("discovery/previewReduce.cases.json");
    assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let mut intent = json!({ "domain": "discovery", "type": "previewReduce", "events": case.input["events"] });
        if let Some(timing) = case.input.get("timing") {
            intent["timing"] = timing.clone();
        }
        let reply = host.ask(intent);
        assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
        parity::assert_same_json(&reply["data"], &case.expected, &case.name);
    }
}

#[test]
fn an_interrupted_sequence_resumes_from_the_state_it_was_given() {
    let host = TestHost::new();
    let first = host.ask(json!({ "domain": "discovery", "type": "previewReduce",
        "events": [{ "type": "hover", "at": 0 }, { "type": "tick", "at": 200 }] }));
    let state = first["data"][1]["state"].clone();
    assert_eq!(state["phase"], "fetching");
    let next = host.ask(json!({ "domain": "discovery", "type": "previewReduce", "state": state,
        "events": [{ "type": "streamFound", "at": 250 }] }));
    assert_eq!(next["data"][0]["state"]["phase"], "buffering");
    assert_eq!(next["data"][0]["deadline"], 8250.0, "la première image a jusqu'à 8 s");
    assert_eq!(next["data"][0]["wantsStream"], true);
}

#[test]
fn the_living_room_timing_matches_the_typescript_rule() {
    let cases = parity::load::<Value, Value>("discovery/previewTimingFor.cases.json");
    assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let delay = case.input.get("delayMs").cloned().unwrap_or(Value::Null);
        let reply =
            host.ask(json!({ "domain": "discovery", "type": "previewTimingFor", "profile": "tv", "delayMs": delay }));
        assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
        parity::assert_same_json(&reply["data"], &case.expected, &case.name);
    }
}

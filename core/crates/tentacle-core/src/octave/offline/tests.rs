use serde_json::{Value, json};

use crate::octave::door::tests::ask;
use crate::parity;

/// Chaque cas porte l'intention (`type` et ses champs) : la règle se prouve par la porte.
#[test]
fn offline_music_matches_the_typescript_rules_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/offline.cases.json");
    assert!(
        cases.len() >= 200,
        "le jeu de cas communs est trop mince : {}",
        cases.len()
    );
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        let reply = ask(intent);
        assert_eq!(reply["status"], "ok", "{} — {reply}", case.name);
        assert_eq!(reply["data"], case.expected, "{}", case.name);
    }
}

/// `trackJson` relu : le cœur range les clés, JavaScript garde leur ordre d'insertion.
fn parsed_track_json(mut data: Value) -> Value {
    if let Some(items) = data.get_mut("items").and_then(Value::as_array_mut) {
        for item in items {
            let text = item["trackJson"].as_str().unwrap_or("").to_owned();
            item["trackJson"] = serde_json::from_str(&text).unwrap_or(Value::Null);
        }
    }
    data
}

/// La garde (`offlineKeepItems`) et « Sur cet appareil » (`offlineDevice`), par la porte.
#[test]
fn keeping_music_matches_the_typescript_rules_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/offline-keep.cases.json");
    assert!(
        cases.len() >= 20,
        "le jeu de cas communs est trop mince : {}",
        cases.len()
    );
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        let reply = ask(intent);
        assert_eq!(reply["status"], "ok", "{} — {reply}", case.name);
        parity::assert_same_json(&parsed_track_json(reply["data"].clone()), &case.expected, &case.name);
    }
}

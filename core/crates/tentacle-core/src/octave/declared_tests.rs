use serde_json::{Value, json};

use crate::octave::door::tests::ask;
use crate::parity;

#[test]
fn the_declared_playback_matches_the_typescript_rule_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/declared.cases.json");
    assert!(cases.len() >= 35, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        intent["type"] = json!("declaredPlayback");
        let reply = ask(intent);
        assert_eq!(reply["status"], "ok", "{} — {reply}", case.name);
        assert_eq!(reply["data"], case.expected, "{}", case.name);
    }
}

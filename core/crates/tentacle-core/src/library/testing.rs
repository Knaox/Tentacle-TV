//! De quoi éprouver le domaine PAR LA PORTE : chaque cas commun de
//! `core/parity/library/` est posé comme une intention `library.*` à un cœur
//! de doublures (`crate::host::testing::TestHost`), et la réponse doit valoir
//! ce que le TypeScript rend.

use serde_json::{Map, Value};

use crate::host::testing::TestHost;
use crate::parity;

/// Pose `library.<kind>` avec les champs de `input` ; rend la réponse entière.
pub fn ask(host: &TestHost, kind: &str, input: &Value) -> Value {
    let mut intent: Map<String, Value> = input.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), Value::from("library"));
    intent.insert("type".to_owned(), Value::from(kind));
    host.ask(Value::Object(intent))
}

/// Deux JSON égaux, à ceci près qu'un nombre est un nombre : `8` vaut `8.0`
/// (JavaScript n'a qu'un type de nombre, serde en distingue deux).
pub fn same_json(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_json(x, y)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, x)| b.get(key).is_some_and(|y| same_json(x, y)))
        }
        _ => left == right,
    }
}

/// La PARITÉ d'une intention : chaque cas commun de `library/<file>` est posé
/// par la porte (`library.<kind>`), et la réponse doit valoir ce que le
/// TypeScript rend. `at_least` : un jeu de cas trop mince n'est pas une preuve.
pub fn assert_door_parity(kind: &str, file: &str, at_least: usize) {
    let cases = parity::load::<Value, Value>(&format!("library/{file}"));
    assert!(cases.len() >= at_least, "{file} : le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let reply = ask(&host, kind, &case.input);
        assert_eq!(reply["status"], "ok", "{file} — {} : {reply}", case.name);
        assert_eq!(reply["type"], kind, "{file} — {}", case.name);
        assert!(
            same_json(&reply["data"], &case.expected),
            "{file} — {}\n  cœur       : {}\n  TypeScript : {}",
            case.name,
            reply["data"],
            case.expected
        );
    }
}

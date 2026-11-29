//! De quoi éprouver un domaine de l'axe PAR LA PORTE : chaque cas commun de
//! `core/parity/<domaine>/` est posé comme une intention à un cœur de
//! doublures, et la réponse doit valoir ce que le TypeScript rend.
//!
//! (En attendant le `parity::assert_door_parity` commun du socle.)

use serde_json::{Map, Value};

use crate::host::testing::TestHost;
use crate::parity;

/// Pose `<domain>.<kind>` avec les champs de `input` ; rend la réponse entière.
pub fn ask(host: &TestHost, domain: &str, kind: &str, input: &Value) -> Value {
    let mut intent: Map<String, Value> = input.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), Value::from(domain));
    intent.insert("type".to_owned(), Value::from(kind));
    host.ask(Value::Object(intent))
}

/// Deux JSON égaux, à ceci près qu'un nombre est un nombre : `8` vaut `8.0`.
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

/// La PARITÉ d'une intention : chaque cas de `<domain>/<kind>.cases.json` est
/// posé par la porte, et la réponse doit valoir ce que le TypeScript rend.
/// `at_least` : un jeu de cas trop mince n'est pas une preuve.
pub fn assert_door_parity(domain: &str, kind: &str, at_least: usize) {
    let file = format!("{domain}/{kind}.cases.json");
    let cases = parity::load::<Value, Value>(&file);
    assert!(
        cases.len() >= at_least,
        "{file} : le jeu de cas communs est trop mince ({})",
        cases.len()
    );
    let host = TestHost::new();
    for case in cases {
        let reply = ask(&host, domain, kind, &case.input);
        assert_eq!(reply["status"], "ok", "{file} — {} : {reply}", case.name);
        assert_eq!(reply["type"], kind, "{file} — {}", case.name);
        // Une réponse `undefined` du TypeScript n'est pas écrite : elle vaut `null`.
        let data = reply.get("data").cloned().unwrap_or(Value::Null);
        assert!(
            same_json(&data, &case.expected),
            "{file} — {}\n  cœur       : {data}\n  TypeScript : {}",
            case.name,
            case.expected
        );
    }
}

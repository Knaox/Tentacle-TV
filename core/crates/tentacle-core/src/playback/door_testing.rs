//! Les tests « par la porte » de la lecture et du hors ligne : une intention
//! JSON, sa réponse JSON, sur l'hôte de test du socle (en mémoire, sans réseau).

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::parity;

/// Une intention JSON → sa réponse JSON, par la porte.
pub fn ask(intent: Value) -> Value {
    TestHost::new().ask(intent)
}

/// Le TEXTE d'une intention → le texte de la réponse : pour ce qui tient à
/// l'ordre des clés, qu'un passage par `serde_json::Value` trierait.
pub fn ask_text(intent: &str) -> String {
    let host = TestHost::new();
    host.block_on(host.core().dispatch(intent))
}

/// Deux JSON disent-ils la même chose ? Les nombres se comparent en valeur
/// (`10` et `10.0` sont le même nombre pour un client), et un champ absent
/// vaut `null` — ce que `JSON.parse` puis une lecture de champ donnent aussi.
pub fn same_json(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_json(x, y)),
        (Value::Object(a), Value::Object(b)) => a
            .keys()
            .chain(b.keys())
            .all(|key| same_json(a.get(key).unwrap_or(&Value::Null), b.get(key).unwrap_or(&Value::Null))),
        _ => left == right,
    }
}

/// Rejoue par la porte un cas sur `step` (un sur `step` suffit à tenir la forme du JSON : la
/// règle elle-même est prouvée cas par cas dans son dossier). `build` fait l'intention, `pick` choisit dans
/// l'attendu ce que la porte rend.
pub fn replay(file: &str, step: usize, build: impl Fn(&Value) -> Value, pick: impl Fn(&Value) -> Value) {
    let cases = parity::load::<Value, Value>(file);
    assert!(!cases.is_empty(), "{file} est vide");
    let host = TestHost::new();
    for case in cases.iter().step_by(step) {
        let reply = host.ask(build(&case.input));
        assert_eq!(reply["status"], "ok", "{file} — {} : {reply}", case.name);
        let expected = pick(&case.expected);
        assert!(
            same_json(&reply["data"], &expected),
            "{file} — {}\n  porte   : {}\n  attendu : {expected}",
            case.name,
            reply["data"]
        );
    }
}

/// L'entrée d'un cas, telle quelle, adressée à ce type du domaine `playback`.
pub fn with_type(kind: &str, input: &Value) -> Value {
    addressed("playback", kind, input)
}

/// L'entrée d'un cas, telle quelle, adressée à ce type de ce domaine.
pub fn addressed(domain: &str, kind: &str, input: &Value) -> Value {
    let mut intent = input.clone();
    intent["domain"] = json!(domain);
    intent["type"] = json!(kind);
    intent
}

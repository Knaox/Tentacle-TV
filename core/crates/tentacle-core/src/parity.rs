//! Les CAS COMMUNS de parité — la preuve qu'une règle portée rend ce que
//! rendait le TypeScript.
//!
//! Un fichier `core/parity/<domaine>/<règle>.cases.json` porte des entrées et
//! ce que l'implémentation TypeScript en rend (`expected`). Il est ÉCRIT par
//! le test de parité du paquet TypeScript (`PARITY_WRITE=1`), qui le vérifie
//! ensuite à chaque passage ; le test Rust le relit ici. Les deux moteurs
//! répondent donc aux mêmes questions, sur pièces.
//!
//! Trois façons de comparer, de la plus proche de la règle à la plus proche
//! du client :
//!
//! ```ignore
//! // 1. La règle seule, typée.
//! for case in parity::load::<Input, Output>("domaine/regle.cases.json") {
//!     assert_eq!(rule(&case.input), case.expected, "{}", case.name);
//! }
//! // 2. Ce que la règle SÉRIALISE (la forme qui traversera la porte).
//! for case in parity::load::<Input, Value>("domaine/regle.cases.json") {
//!     parity::assert_same_json(&rule(&case.input), &case.expected, &case.name);
//! }
//! // 3. L'intention entière, par la porte : `domaine.type`, l'entrée du cas
//! //    pour champs, au moins 20 cas.
//! parity::assert_door_parity("domaine", "type", "domaine/regle.cases.json", 20);
//! ```

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::host::testing::TestHost;

/// Un cas : son nom, l'entrée, et ce que le TypeScript en rend.
#[derive(Serialize, Deserialize)]
pub struct Case<I, O> {
    pub name: String,
    pub input: I,
    pub expected: O,
}

/// Le fichier tel que l'écrit le harnais TypeScript.
#[derive(Serialize, Deserialize)]
struct CaseFile<I, O> {
    cases: Vec<Case<I, O>>,
}

/// Lit `core/parity/<relative>`. Un fichier absent ou illisible arrête le
/// test : une parité qui ne se prouve pas n'est pas une parité.
pub fn load<I: DeserializeOwned, O: DeserializeOwned>(relative: &str) -> Vec<Case<I, O>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../parity")
        .join(relative);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cas de parité illisibles ({}) : {error}", path.display()));
    let file: CaseFile<I, O> = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("cas de parité mal formés ({}) : {error}", path.display()));
    file.cases
}

/// Deux JSON égaux AU SENS DE JAVASCRIPT : un nombre est un nombre (`8` vaut
/// `8.0` — serde en distingue deux, JavaScript n'en a qu'un), tout le reste à
/// l'identique. Une clé absente n'est PAS une clé `null` : c'est la forme
/// exacte qui traverse la porte que l'on compare (`same_json_lenient` sinon).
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

/// Comme `same_json`, mais une clé absente vaut une clé `null` — ce que lit
/// un client (`objet.champ ?? …`). À n'employer que là où le TypeScript
/// d'origine omet un champ que le cœur écrit `null` (ou l'inverse) et où
/// aucun client ne fait la différence : le dire dans le test.
pub fn same_json_lenient(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_json_lenient(x, y))
        }
        (Value::Object(a), Value::Object(b)) => a
            .keys()
            .chain(b.keys())
            .all(|key| same_json_lenient(a.get(key).unwrap_or(&Value::Null), b.get(key).unwrap_or(&Value::Null))),
        _ => left == right,
    }
}

/// Arrête le test si `actual`, SÉRIALISÉ, ne vaut pas ce que le TypeScript a
/// rendu ; nomme le cas.
pub fn assert_same_json<T: Serialize + ?Sized>(actual: &T, expected: &Value, name: &str) {
    let actual = serde_json::to_value(actual).unwrap_or_else(|error| panic!("{name} : sérialisation — {error}"));
    assert!(
        same_json(&actual, expected),
        "parité rompue — {name}\n  cœur       : {actual}\n  TypeScript : {expected}"
    );
}

/// L'intention `<domain>.<kind>` dont les champs sont ceux de `input` (un
/// objet ; autre chose : une intention sans champ).
pub fn door_intent(domain: &str, kind: &str, input: &Value) -> Value {
    let mut intent: Map<String, Value> = input.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), Value::from(domain));
    intent.insert("type".to_owned(), Value::from(kind));
    Value::Object(intent)
}

/// La PARITÉ d'une intention, PAR LA PORTE : chaque cas de `core/parity/<file>`
/// est posé comme l'intention `<domain>.<kind>` à un cœur de doublures, et les
/// données de la réponse doivent valoir ce que le TypeScript rend.
///
/// `at_least` : un jeu de cas trop mince n'est pas une preuve — et un fichier
/// vidé par erreur ne passe pas.
pub fn assert_door_parity(domain: &str, kind: &str, file: &str, at_least: usize) {
    assert_door_parity_on(&TestHost::new(), domain, kind, file, at_least);
}

/// `assert_door_parity` sur un hôte PRÉPARÉ : une session ouverte
/// (`TestHost::with_direct_session`), des réponses posées, une heure avancée.
/// Tous les cas passent par le même cœur, dans l'ordre du fichier.
pub fn assert_door_parity_on(host: &TestHost, domain: &str, kind: &str, file: &str, at_least: usize) {
    let cases = load::<Value, Value>(file);
    assert!(
        cases.len() >= at_least,
        "{file} : le jeu de cas communs est trop mince ({} cas, {at_least} attendus)",
        cases.len()
    );
    assert_door_cases(host, domain, kind, file, &cases);
}

/// Des cas déjà lus (ou triés, ou réduits par le test), rejoués par la porte.
pub fn assert_door_cases(host: &TestHost, domain: &str, kind: &str, label: &str, cases: &[Case<Value, Value>]) {
    for case in cases {
        let reply = host.ask(door_intent(domain, kind, &case.input));
        assert_eq!(reply["status"], "ok", "{label} — {} : {reply}", case.name);
        assert_eq!(reply["type"], kind, "{label} — {} : {reply}", case.name);
        // Une réponse sans données (`undefined` côté TypeScript) vaut `null`.
        let data = reply.get("data").cloned().unwrap_or(Value::Null);
        assert!(
            same_json(&data, &case.expected),
            "parité rompue par la porte — {label} — {}\n  cœur       : {data}\n  TypeScript : {}",
            case.name,
            case.expected
        );
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn numbers_compare_as_javascript_numbers() {
        assert!(same_json(&json!({ "a": 8.0 }), &json!({ "a": 8 })));
        assert!(same_json(&json!([1, 2.5, -0.0]), &json!([1.0, 2.5, 0])));
        assert!(!same_json(&json!({ "a": 1 }), &json!({ "a": 2 })));
        assert!(!same_json(&json!("8"), &json!(8)));
    }

    #[test]
    fn an_absent_key_is_not_a_null_key_unless_asked() {
        assert!(!same_json(&json!({ "a": null }), &json!({})));
        assert!(!same_json(&json!({}), &json!({ "a": null })));
        assert!(!same_json(&json!([1]), &json!([1, 2])));
        assert!(same_json_lenient(
            &json!({ "a": null, "b": [{ "c": 1 }] }),
            &json!({ "b": [{ "c": 1.0, "d": null }] })
        ));
        assert!(!same_json_lenient(&json!({ "a": 1 }), &json!({})));
    }

    #[test]
    fn a_serialized_answer_is_compared_as_it_will_cross_the_door() {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Answer {
            run_time_ticks: i64,
            name: Option<&'static str>,
        }
        let answer = Answer {
            run_time_ticks: 5000,
            name: None,
        };
        assert_same_json(&answer, &json!({ "runTimeTicks": 5000.0, "name": null }), "un cas");
    }

    #[test]
    fn the_intent_carries_the_fields_of_the_case() {
        assert_eq!(
            door_intent("library", "sort", &json!({ "by": "name", "type": "écrasé" })),
            json!({ "domain": "library", "type": "sort", "by": "name" })
        );
        assert_eq!(
            door_intent("probe", "ping", &Value::Null),
            json!({ "domain": "probe", "type": "ping" })
        );
    }

    fn probe_case(count: u32, expected: Value) -> Case<Value, Value> {
        Case {
            name: format!("{count} cartes"),
            input: json!({ "count": count }),
            expected,
        }
    }

    #[test]
    fn a_whole_intent_is_proved_through_the_door() {
        let host = TestHost::new();
        let two = host.ask(json!({ "domain": "probe", "type": "cards", "count": 2 }))["data"].clone();
        assert_eq!(two.as_array().map(Vec::len), Some(2));
        assert_door_cases(
            &host,
            "probe",
            "cards",
            "sonde",
            &[probe_case(2, two), probe_case(0, json!([]))],
        );
    }

    #[test]
    #[should_panic(expected = "parité rompue par la porte — sonde — 1 cartes")]
    fn a_different_answer_stops_the_test_and_names_the_case() {
        assert_door_cases(&TestHost::new(), "probe", "cards", "sonde", &[probe_case(1, json!([]))]);
    }

    #[test]
    #[should_panic(expected = "trop mince")]
    fn too_few_cases_are_not_a_proof() {
        assert_door_parity(
            "session",
            "verifyServer",
            "session/normalize_server_url.cases.json",
            100_000,
        );
    }
}

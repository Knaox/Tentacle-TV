//! La parité de l'énergie de la houle avec le TypeScript (`oceanEnergy.parity.test.ts`) : cas communs
//! `core/parity/octave/swell-energy.cases.json`, rejoués par la PORTE (`octave.page` › `swellEnergy`). Les
//! nombres se comparent à 1e-9 près : `exp` et `pow` viennent d'une bibliothèque de maths par langage.

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::parity;

/// Deux valeurs JSON égales, les nombres à 1e-9 près (relatif au-delà de 1).
fn close(got: &Value, expected: &Value) -> bool {
    match (got, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap_or(f64::NAN), b.as_f64().unwrap_or(f64::NAN));
            (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| close(value, other)))
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b)),
        _ => got == expected,
    }
}

#[test]
fn la_houle_rend_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Vec<Value>, Vec<Value>>("octave/swell-energy.cases.json");
    assert!(cases.len() >= 40, "trop peu de suites : {}", cases.len());
    for case in cases {
        let (mut state, mut shown) = (Value::Null, Value::Null);
        for (index, (step, expected)) in case.input.iter().zip(&case.expected).enumerate() {
            let ask = json!({ "domain": "octave", "type": "page", "op": "swellEnergy", "state": state,
                "levelDb": step["levelDb"], "dtMs": step["dtMs"], "trackChanged": step["trackChanged"], "shown": shown });
            let told = host.ask(ask)["data"]["swell"].clone();
            assert!(
                close(&told, expected),
                "« {} », pas {index} : {told} au lieu de {expected}",
                case.name
            );
            state = told["state"].clone();
            if told["changed"] == true {
                shown = told["drive"].clone();
            }
        }
    }
}

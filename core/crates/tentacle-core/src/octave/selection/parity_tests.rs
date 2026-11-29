//! La parité de la sélection avec le TypeScript (`selection.parity.test.ts`) : cas communs
//! `core/parity/octave/selection.cases.json` et `selection-actions.cases.json`, rejoués par la PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::parity;

fn ask(host: &TestHost, op: Value) -> Value {
    let mut intent = op;
    intent["domain"] = json!("octave");
    intent["type"] = json!("selection");
    host.ask(intent)["data"].clone()
}

fn state_view(told: &Value) -> Value {
    json!({ "state": told["state"], "selecting": told["selecting"] })
}

#[test]
fn les_suites_de_gestes_rendent_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Vec<Value>, Vec<Value>>("octave/selection.cases.json");
    assert!(cases.len() >= 100, "trop peu de suites : {}", cases.len());
    for case in cases {
        let mut state = json!({ "owner": null, "keys": [], "anchor": null, "open": false });
        let got: Vec<Value> = case
            .input
            .iter()
            .map(|step| {
                let owner = step["owner"].clone();
                let told = match step["op"].as_str().unwrap_or_default() {
                    "click" => {
                        let modifiers = json!({ "metaKey": step["meta"], "ctrlKey": step["ctrl"], "shiftKey": step["shift"] });
                        let told = ask(&host, json!({ "op": "click", "modifiers": modifiers, "selecting": step["selecting"] }));
                        return json!({ "gesture": told["gesture"] });
                    }
                    "apply" => ask(
                        &host,
                        json!({ "op": "apply", "state": state, "owner": owner, "order": step["order"], "key": step["key"], "gesture": step["gesture"] }),
                    ),
                    "open" => ask(&host, json!({ "op": "open", "owner": owner })),
                    "selectAll" => ask(
                        &host,
                        json!({ "op": "selectAll", "owner": owner, "order": step["order"], "open": step["open"] }),
                    ),
                    "prune" => ask(&host, json!({ "op": "prune", "state": state, "owner": owner, "order": step["order"] })),
                    _ => {
                        let told = ask(&host, json!({ "op": "ordered", "order": step["order"], "keys": state["keys"] }));
                        return json!({ "keys": told["keys"] });
                    }
                };
                state = told["state"].clone();
                state_view(&told)
            })
            .collect();
        assert_eq!(got, case.expected, "« {} »", case.name);
    }
}

#[test]
fn la_barre_offre_ce_qu_offre_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Value, Value>("octave/selection-actions.cases.json");
    assert!(cases.len() >= 60);
    for case in cases {
        let told = ask(
            &host,
            json!({ "op": "actions", "context": case.input["context"], "tracks": case.input["tracks"] }),
        );
        assert_eq!(
            json!({ "actions": told["actions"], "like": told["like"] }),
            case.expected,
            "« {} »",
            case.name
        );
    }
}

#[test]
fn le_retrait_d_une_playlist_rend_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Value, Value>("octave/removal.cases.json");
    assert!(cases.len() >= 80, "trop peu de retraits : {}", cases.len());
    for case in cases {
        let input = &case.input;
        let plan = ask(
            &host,
            json!({ "op": "removal", "rows": input["rows"], "keys": input["keys"], "pending": input["pending"] }),
        )["removal"]
            .clone();
        let count = plan["entries"].as_array().map_or(0, Vec::len) + plan["waits"].as_array().map_or(0, Vec::len);
        let mixed = case.expected["mixed"].clone();
        let restored = ask(&host, json!({ "op": "restoreOrder", "entries": mixed }))["restore"].clone();
        let got = json!({ "plan": plan, "count": count, "mixed": mixed, "restored": restored });
        assert!(
            parity::same_json(&got, &case.expected),
            "« {} » : {got}\n  attendu : {}",
            case.name,
            case.expected
        );
    }
}

//! La parité du bilan d'import avec le TypeScript (`importReport.parity.test.ts`) : cas communs
//! `core/parity/octave/import-report.cases.json` — `report_of` sur un résultat du cœur et ce que l'extension en a fait.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::flow::report_of;
use super::outside::{Confided, Outcome};
use crate::parity;

fn confided(outside: &Value) -> Option<Confided> {
    let ints = |key: &str| outside[key].as_array().into_iter().flatten().filter_map(Value::as_i64);
    match outside["kind"].as_str()? {
        "refused" => Some(Confided {
            outcome: Outcome::Refused(outside["reason"].as_str().map(str::to_owned)),
            ..Confided::none()
        }),
        "done" => Some(Confided {
            added: outside["added"].as_i64().unwrap_or(0),
            own: outside["own"].as_i64().unwrap_or(0),
            outcome: Outcome::Done(
                outside["skipped"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|pair| Some((pair[0].as_i64()?, pair[1].as_str()?.to_owned())))
                    .collect::<HashMap<_, _>>(),
            ),
            overflow: ints("overflow").collect::<HashSet<_>>(),
        }),
        _ => None,
    }
}

#[test]
fn le_bilan_rend_ce_que_rend_le_typescript() {
    let cases = parity::load::<Value, Value>("octave/import-report.cases.json");
    assert!(cases.len() >= 40, "trop peu de cas : {}", cases.len());
    for case in cases {
        let mut result = case.input["result"].clone();
        result["playlistId"] = json!("pl");
        let outside = confided(&case.input["outside"]);
        let report = serde_json::to_value(report_of(&result, outside.as_ref()).expect("un bilan")).expect("JSON");
        let got = json!({ "kept": report["kept"], "total": report["total"], "parts": report["parts"],
            "outsideRefused": report["outsideRefused"], "reasons": report["reasons"], "folded": report["folded"],
            "unlisted": report["unlisted"], "listed": report["listed"] });
        assert_eq!(got, case.expected, "« {} »", case.name);
    }
}

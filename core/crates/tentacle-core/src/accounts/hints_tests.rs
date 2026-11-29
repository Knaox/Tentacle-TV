//! Les rappels masquables, face aux cas communs écrits par le TypeScript
//! (`dismissibleHints.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::hints::*;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    Contract,
    IsDismissibleHint {
        #[serde(default)]
        value: Value,
    },
    IsHintMark {
        #[serde(default)]
        value: Value,
    },
    Normalize {
        #[serde(default)]
        raw: Value,
    },
    Stored {
        #[serde(default)]
        dismissed: Value,
        #[serde(default)]
        marks: Value,
    },
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/hints.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::Contract => value!({
                "hints": DISMISSIBLE_HINTS, "legacyKnown": LEGACY_KNOWN_HINTS, "markMaxLength": HINT_MARK_MAX_LENGTH,
            }),
            Op::IsDismissibleHint { value } => json(is_dismissible_hint(&value)),
            Op::IsHintMark { value } => json(is_hint_mark(&value)),
            Op::Normalize { raw } => value!({
                "dismissed": normalize_dismissed_hints(&raw),
                "marks": marks_object(&normalize_hint_marks(&raw)),
                "known": normalize_known_hints(&raw),
            }),
            Op::Stored { dismissed, marks } => json(stored_hint_entries(&dismissed, &marks)),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn a_server_from_before_marks_and_known_reads_as_it_did() {
    let old = read_hints_response(&value!({ "dismissed": ["trailerHelp", "autre"] }));
    assert_eq!((old.dismissed, old.known), (vec!["trailerHelp"], vec!["trailerHelp"]));
    assert!(old.marks.is_empty());
    let recent = read_hints_response(&value!({
        "dismissed": ["familyPin", "serverUpdate"], "marks": { "serverUpdate": "1.40.0" }, "known": ["familyPin", "serverUpdate", "futur"],
    }));
    assert_eq!(recent.dismissed, vec!["serverUpdate", "familyPin"]);
    assert_eq!(recent.marks.get("serverUpdate"), Some(&value!("1.40.0")));
    assert_eq!(recent.known, vec!["serverUpdate", "familyPin"]);
}

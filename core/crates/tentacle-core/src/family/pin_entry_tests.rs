//! Le pavé du code PIN et la lecture des dates, face aux cas communs écrits
//! par le TypeScript (`familyPinEntry.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::iso_date::js_date_parse;
use super::pin_entry::*;
use super::profile_refusal::ProfileRefusal;
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    DateParse { text: String },
    PinEntryFor { locked_until: Option<String>, now: i64 },
    Press { entry: PinEntry, digit: String },
    Erase { entry: PinEntry },
    Refused { entry: PinEntry, refusal: ProfileRefusal },
    Lock { entry: PinEntry, now: i64 },
    Sequence { keys: Vec<String> },
}

fn run(op: Op) -> Value {
    match op {
        Op::DateParse { text } => json(js_date_parse(&text)),
        Op::PinEntryFor { locked_until, now } => json(pin_entry_for(locked_until.as_deref(), now)),
        Op::Press { entry, digit } => json(press_pin_digit(&entry, &digit)),
        Op::Erase { entry } => json(erase_pin_digit(&entry)),
        Op::Refused { entry, refusal } => json(pin_refused(&entry, &refusal)),
        Op::Lock { entry, now } => value!({
            "lapsed": pin_lock_lapsed(&entry, now),
            "remainingMs": pin_lock_remaining_ms(&entry, now),
        }),
        Op::Sequence { keys } => {
            let mut entry = pin_entry_start();
            let mut submitted = Vec::new();
            for key in keys {
                if key == "<" {
                    entry = erase_pin_digit(&entry);
                    continue;
                }
                let pressed = press_pin_digit(&entry, &key);
                entry = pressed.entry;
                submitted.extend(pressed.submit);
            }
            value!({ "entry": entry, "submitted": submitted, "digits": PIN_DIGITS })
        }
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/pinEntry.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn the_fourth_digit_submits_once() {
    let mut entry = pin_entry_start();
    for digit in ["1", "2", "3"] {
        let pressed = press_pin_digit(&entry, digit);
        assert_eq!(pressed.submit, None);
        entry = pressed.entry;
    }
    let pressed = press_pin_digit(&entry, "4");
    assert_eq!(pressed.submit.as_deref(), Some("1234"));
    // Le code est parti : le pavé ne prend plus rien.
    assert_eq!(press_pin_digit(&pressed.entry, "5").submit, None);
}

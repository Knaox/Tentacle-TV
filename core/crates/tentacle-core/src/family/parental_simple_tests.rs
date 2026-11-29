//! Le contrôle parental simplifié et le rappel du PIN, face aux cas communs
//! écrits par le TypeScript (`familyParentalSimple.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::parental::GuestParentalControls;
use super::parental_age::*;
use super::parental_libraries::*;
use super::pin_reminder::{FAMILY_PIN_HINT, FamilyPinReminderInput, family_pin_reminder};
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Tiers,
    Age {
        ratings: Vec<ParentalRating>,
        controls: GuestParentalControls,
        /// Un nombre, `null` (plafond sans limite) ou `"none"` (pas de plafond).
        ceiling: Value,
    },
    Set {
        ratings: Vec<ParentalRating>,
        controls: GuestParentalControls,
    },
    Names {
        ratings: Vec<ParentalRating>,
        score: i64,
        sub_score: Option<i64>,
    },
    Libraries {
        available: Vec<ParentalLibraryOption>,
        allowed: Option<Vec<String>>,
        toggle: String,
    },
    PinReminder {
        input: FamilyPinReminderInput,
    },
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/parentalSimple.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::Tiers => value!({
                "tiers": PARENTAL_AGE_TIERS,
                "keys": PARENTAL_AGE_TIERS.map(parental_age_key),
                "pinHint": FAMILY_PIN_HINT,
            }),
            Op::Age {
                ratings,
                controls,
                ceiling,
            } => {
                let ceiling = ceiling.as_i64();
                let choices = parental_age_choices(&ratings);
                let current = current_parental_age(&choices, &controls, &ratings);
                value!({
                    "slots": parental_age_slots(&choices, &current),
                    "capped": choices.iter().map(|choice| capped_by_ceiling(choice, ceiling)).collect::<Vec<_>>(),
                    "currentCapped": current_capped_by_ceiling(&choices, &current, ceiling),
                    "choices": choices,
                    "current": current,
                })
            }
            Op::Set { ratings, controls } => json(
                parental_age_choices(&ratings)
                    .iter()
                    .map(|choice| with_parental_age(&controls, choice))
                    .collect::<Vec<_>>(),
            ),
            Op::Names {
                ratings,
                score,
                sub_score,
            } => json(parental_rating_names(&ratings, score, sub_score)),
            Op::Libraries {
                available,
                allowed,
                toggle,
            } => value!({
                "rows": parental_library_rows(&available, allowed.as_deref()),
                "toggled": toggle_parental_library(&available, allowed.as_deref(), &toggle),
                "count": parental_libraries_count(&available, allowed.as_deref()),
            }),
            Op::PinReminder { input } => json(family_pin_reminder(&input)),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn the_last_library_cannot_be_unchecked() {
    let library = |id: &str| ParentalLibraryOption {
        id: id.to_owned(),
        name: id.to_owned(),
        collection_type: None,
    };
    let available = [library("a"), library("b")];
    let only_a = vec!["a".to_owned()];
    assert_eq!(
        toggle_parental_library(&available, Some(&only_a), "a"),
        ParentalLibrariesToggle::Last
    );
    // Tout coché s'envoie « toutes » : une bibliothèque créée plus tard y entre.
    assert_eq!(
        toggle_parental_library(&available, Some(&only_a), "b"),
        ParentalLibrariesToggle::Set { allowed: None }
    );
}

//! « Qui regarde ? » hors des TV, face aux cas communs écrits par le
//! TypeScript (`familyPicker.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::picker::*;
use super::picker_device::*;
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    IsPickerPlatform {
        #[serde(default)]
        value: Value,
    },
    LaunchAskedOn {
        settings: FamilyLaunchSettings,
        platform: String,
    },
    Stay {
        listing: PickerListing,
        stay: Option<PickerStay>,
        now: i64,
    },
    Device {
        listing: PickerListing,
        choice: PickerDeviceChoice,
        stay: Option<PickerStay>,
        #[serde(default)]
        legacy: Option<bool>,
        now: i64,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::IsPickerPlatform { value } => json(is_picker_platform(&value)),
        Op::LaunchAskedOn { settings, platform } => json(launch_asked_on(&settings, &platform)),
        Op::Stay { listing, stay, now } => value!({
            "state": stay.as_ref().map(|stay| picker_stay_state(&listing, stay, now)),
            "overrides": stay_overrides_picker(&listing, stay.as_ref(), now),
            "checked": picker_stay_checked(&listing, stay.as_ref(), now),
            "of": listing.profiles.iter().map(picker_stay_of).collect::<Vec<_>>(),
        }),
        Op::Device {
            listing,
            choice,
            stay,
            legacy,
            now,
        } => value!({
            "policy": desktop_launch_policy(&listing),
            "allowed": launch_allowed(&listing),
            "askedByServer": launch_asked_by_server(&listing, legacy),
            "proposes": device_proposes(&listing, choice),
            "atLaunch": device_at_launch(&listing, choice),
            "stayInitial": picker_stay_initial(&listing, choice, stay.as_ref(), now),
        }),
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/picker.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

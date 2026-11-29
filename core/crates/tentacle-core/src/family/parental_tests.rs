//! Le contrôle parental, face aux cas communs écrits par le TypeScript
//! (`familyParental.parity.test.ts`).

use serde::Deserialize;
use serde_json::Value;

use super::parental::{
    AccessScheduleDto, GuestParentalCeiling, GuestParentalControls, effective_guest_parental, guest_parental_none,
    guest_schedule_never, intersect_schedules,
};
use super::roles::is_parental_none;
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    IntersectSchedules {
        a: Vec<AccessScheduleDto>,
        b: Vec<AccessScheduleDto>,
    },
    EffectiveGuestParental {
        ceiling: GuestParentalCeiling,
        wanted: GuestParentalControls,
    },
    IsParentalNone {
        controls: GuestParentalControls,
    },
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/parental.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::IntersectSchedules { a, b } => json(intersect_schedules(&a, &b)),
            Op::EffectiveGuestParental { ceiling, wanted } => json(effective_guest_parental(&ceiling, &wanted)),
            Op::IsParentalNone { controls } => json(is_parental_none(&controls)),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn disjoint_schedules_never_open() {
    let slot = |day: &str, start: f64, end: f64| AccessScheduleDto {
        day_of_week: day.to_owned(),
        start_hour: start,
        end_hour: end,
    };
    // Une liste vide voudrait dire « à toute heure » chez Jellyfin.
    let never = intersect_schedules(&[slot("Monday", 8.0, 12.0)], &[slot("Tuesday", 8.0, 12.0)]);
    assert_eq!(never, guest_schedule_never());
    assert!(is_parental_none(&guest_parental_none()));
}

//! La bannière qui tourne : la parité avec `billboardActivity.ts` et `remainingInCycle`
//! (`core/parity/library/billboard*.cases.json`), puis l'inactivité.

use serde::Deserialize;

use super::{
    BILLBOARD_IDLE_MS, BillboardActivity, BillboardPlacement, billboard_activity, billboard_idle, remaining_in_cycle,
};
use crate::parity;

#[test]
fn the_activity_follows_the_web_rule() {
    let cases = parity::load::<BillboardPlacement, BillboardActivity>("library/billboardActivity.cases.json");
    assert_eq!(cases.len(), 16, "les seize placements");
    for case in cases {
        assert_eq!(billboard_activity(case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cycle {
    rotate_ms: f64,
    cycle_started_at: f64,
    now: f64,
}

#[test]
fn the_cycle_left_follows_the_web_rule() {
    let cases = parity::load::<Cycle, f64>("library/billboardCycle.cases.json");
    assert!(cases.len() >= 8);
    for case in cases {
        let Cycle {
            rotate_ms,
            cycle_started_at,
            now,
        } = case.input;
        assert_eq!(
            remaining_in_cycle(rotate_ms, cycle_started_at, now),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn nobody_in_front_for_twenty_seconds_is_idle() {
    assert!(!billboard_idle(0.0));
    assert!(!billboard_idle(BILLBOARD_IDLE_MS - 1.0));
    assert!(billboard_idle(BILLBOARD_IDLE_MS));
}

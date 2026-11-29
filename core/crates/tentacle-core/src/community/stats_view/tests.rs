//! La lecture des statistiques, contre les cas communs du TypeScript.

use serde::Deserialize;
use serde_json::{Value, json};

use super::badges::{BADGES_MAX, BadgeInput, viewer_badges};
use super::rhythm::{analyze_rhythm, heat_level, nice_axis};
use crate::parity;

#[derive(Deserialize)]
struct GridInput {
    grid: Vec<f64>,
}

#[derive(Deserialize)]
struct AxisInput {
    max: f64,
}

#[derive(Deserialize)]
struct StatsInput {
    stats: Value,
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    for case in parity::load::<GridInput, Value>("community/stats-rhythm.cases.json") {
        let max = case.input.grid.iter().copied().fold(0.0, f64::max);
        let got = json!({
            "rhythm": analyze_rhythm(&case.input.grid),
            "heat": case.input.grid.iter().map(|value| heat_level(*value, max)).collect::<Vec<f64>>(),
        });
        parity::assert_same_json(&got, &case.expected, &case.name);
    }
    for case in parity::load::<AxisInput, Value>("community/stats-axis.cases.json") {
        parity::assert_same_json(&nice_axis(case.input.max, 4.0), &case.expected, &case.name);
    }
    for case in parity::load::<StatsInput, Value>("community/stats-badges.cases.json") {
        let input: BadgeInput = serde_json::from_value(case.input.stats.clone()).unwrap();
        let grid: Vec<f64> = serde_json::from_value(case.input.stats["rhythm"]["grid"].clone()).unwrap();
        let got = viewer_badges(&input, BADGES_MAX, &analyze_rhythm(&grid));
        parity::assert_same_json(&got, &case.expected, &case.name);
    }
}

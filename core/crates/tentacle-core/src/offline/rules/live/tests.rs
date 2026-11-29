//! Le suivi en direct, éprouvé seul puis contre le TypeScript (cas communs).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;
use crate::offline::rules::parity_exact::assert_exact;
use crate::parity;

const NOW: f64 = 1_700_000_000_000.0;

#[test]
fn the_end_is_smoothed_and_never_already_past() {
    let first = next_live_estimate(None, Some(600_000.0), NOW, LIVE_ESTIMATE_TAU_MS);
    assert_eq!(first.map(|estimate| estimate.ends_at_ms), Some(NOW + 600_000.0));
    // Une fin brute qui bondit d'une minute : la fin lissée n'en prend qu'une part.
    let later = next_live_estimate(first.as_ref(), Some(660_000.0), NOW + 1_000.0, LIVE_ESTIMATE_TAU_MS);
    let ends_at = later.map_or(0.0, |estimate| estimate.ends_at_ms);
    assert!(ends_at > NOW + 600_000.0 && ends_at < NOW + 610_000.0);
    // On ne sait pas dire : l'estimation s'efface.
    assert_eq!(
        next_live_estimate(first.as_ref(), None, NOW, LIVE_ESTIMATE_TAU_MS),
        None
    );
    let past = next_live_estimate(first.as_ref(), Some(0.0), NOW + 3_600_000.0, 1.0);
    assert_eq!(past.map(|estimate| estimate.ends_at_ms), Some(NOW + 3_601_000.0));
}

#[test]
fn a_new_end_is_published_only_when_it_moves_frankly() {
    assert!(!should_publish_estimate(
        Some(NOW + 60_000.0),
        Some(NOW + 80_000.0),
        NOW
    ));
    assert!(should_publish_estimate(Some(NOW + 60_000.0), Some(NOW + 90_000.0), NOW));
    assert!(should_publish_estimate(None, Some(NOW + 90_000.0), NOW));
    assert!(!should_publish_estimate(None, None, NOW));
}

#[test]
fn halfway_the_virtual_start_is_as_far_behind_as_the_end_is_ahead() {
    let content = |phase: &str, percent, ends_at_ms| OfflineLiveBarContent {
        phase: phase.to_owned(),
        percent,
        ends_at_ms,
    };
    let half = content("transferring", Some(50.0), Some(NOW + 60_000.0));
    assert_eq!(live_bar_start_ms(&half, NOW), Some(NOW - 60_000.0));
    assert_eq!(live_bar_start_ms(&content("estimating", Some(30.0), None), NOW), None);
    assert_eq!(
        live_bar_start_ms(&content("transferring", Some(100.0), Some(NOW + 1_000.0)), NOW),
        None
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EstimateStep {
    raw_eta_ms: Option<f64>,
    now_ms: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EstimateInput {
    tau_ms: Option<f64>,
    steps: Vec<EstimateStep>,
}

#[derive(Serialize)]
struct EstimateAfter {
    estimate: Option<OfflineLiveEstimate>,
    publish: bool,
}

#[test]
fn the_estimate_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<EstimateInput, Value>("offline/live.estimate.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let tau_ms = case.input.tau_ms.unwrap_or(LIVE_ESTIMATE_TAU_MS);
        let (mut estimate, mut shown): (Option<OfflineLiveEstimate>, Option<f64>) = (None, None);
        let steps: Vec<EstimateAfter> = case
            .input
            .steps
            .iter()
            .map(|step| {
                estimate = next_live_estimate(estimate.as_ref(), step.raw_eta_ms, step.now_ms, tau_ms);
                let next = estimate.map(|estimate| estimate.ends_at_ms);
                let publish = should_publish_estimate(shown, next, step.now_ms);
                if publish {
                    shown = next;
                }
                EstimateAfter { estimate, publish }
            })
            .collect();
        assert_exact(&steps, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishInput {
    shown: Option<f64>,
    next: Option<f64>,
    now_ms: f64,
}

#[derive(Deserialize)]
struct PublishExpected {
    publish: bool,
    constants: [f64; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BarInput {
    #[serde(flatten)]
    content: OfflineLiveBarContent,
    now_ms: f64,
}

#[test]
fn publishing_and_the_bar_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<PublishInput, PublishExpected>("offline/live.publish.cases.json");
    assert_eq!(cases.len(), 200);
    let constants = [
        LIVE_ESTIMATE_TAU_MS,
        LIVE_PUBLISH_MIN_SHIFT_MS,
        LIVE_PUBLISH_SHIFT_RATIO,
    ];
    for case in cases {
        let publish = should_publish_estimate(case.input.shown, case.input.next, case.input.now_ms);
        assert_eq!(publish, case.expected.publish, "{}", case.name);
        assert_eq!(constants, case.expected.constants, "constantes");
    }
    let bars = parity::load::<BarInput, Option<f64>>("offline/live.bar.cases.json");
    assert_eq!(bars.len(), 350);
    for case in bars {
        let start = live_bar_start_ms(&case.input.content, case.input.now_ms);
        assert_eq!(start, case.expected, "{}", case.name);
    }
}

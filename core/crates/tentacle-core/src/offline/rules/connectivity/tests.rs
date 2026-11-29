//! La connectivité, éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

const CFG: OfflineHysteresisConfig = OfflineHysteresisConfig {
    flip_threshold: 2.0,
    dwell_ms: 10_000.0,
};

#[test]
fn the_first_probe_is_the_truth_then_two_opposite_results_flip() {
    let first = apply_probe_result(&INITIAL_HYSTERESIS, true, 0.0, &CFG);
    assert!(first.flipped && first.next.reachable == Some(true));
    let doubt = apply_probe_result(&first.next, false, 1_000.0, &CFG);
    assert!(!doubt.flipped && doubt.want_confirm);
    // La bascule vers l'échec n'attend pas le temps de séjour.
    let down = apply_probe_result(&doubt.next, false, 2_000.0, &CFG);
    assert!(down.flipped && down.next.reachable == Some(false));
    // Le retour, lui, l'attend.
    let early = apply_probe_result(&down.next, true, 3_000.0, &CFG);
    let still = apply_probe_result(&early.next, true, 4_000.0, &CFG);
    assert!(!still.flipped && still.want_confirm);
    let back = apply_probe_result(&still.next, true, 12_000.0, &CFG);
    assert!(back.flipped && back.next.reachable == Some(true));
}

#[test]
fn a_lost_link_flips_at_once_and_manual_mode_always_wins() {
    let online = apply_probe_result(&INITIAL_HYSTERESIS, true, 0.0, &CFG).next;
    let lost = apply_link_lost(&online, 500.0);
    assert!(lost.flipped && lost.next.reachable == Some(false));
    assert!(!apply_link_lost(&lost.next, 600.0).flipped);
    assert_eq!(derive_state(true, Some(true)), OfflineConnectivityState::OfflineManual);
    assert_eq!(derive_state(false, None), OfflineConnectivityState::Checking);
    assert_eq!(derive_link_quality(None), OfflineLinkQuality::Fast);
    assert_eq!(derive_link_quality(Some(false)), OfflineLinkQuality::Slow);
}

#[test]
fn without_a_link_a_failed_probe_stays_a_network_cause() {
    let failed = OfflineProbeMeasure {
        ok: false,
        reason: Some(OfflineReason::Backend),
        latency_ms: None,
    };
    let down = apply_probe(&INITIAL_CONNECTIVITY_CORE, &failed, 0.0, &CFG, true);
    assert_eq!(down.next.reason, Some(OfflineReason::Network));
    assert!(is_device_side_reason(down.next.reason));
    // La cause SEULE change : l'instantané est à reconstruire.
    let accused = apply_probe(&down.next, &failed, 1_000.0, &CFG, false);
    assert!(accused.changed && accused.next.reason == Some(OfflineReason::Backend));
}

#[test]
fn unknown_is_never_a_lost_link_and_cellular_under_wifi_only_suspends() {
    let link = |kind: &str, is_connected, is_internet_reachable| OfflineNetworkLinkState {
        kind: Some(kind.to_owned()),
        is_connected,
        is_internet_reachable,
    };
    assert!(!is_link_lost(&link("UNKNOWN", Some(true), Some(false))));
    assert!(is_link_lost(&link("wifi", Some(true), Some(false))));
    assert_eq!(
        map_network_type(&link("Cellular", None, None)),
        OfflineNetworkType::Cellular
    );
    let ctx = OfflineWifiOnlyContext {
        wifi_only: true,
        network_type: OfflineNetworkType::Cellular,
        cellular_ack: false,
        reachable: None,
    };
    assert_eq!(wifi_only_action(&ctx), OfflineWifiOnlyAction::Suspend);
    let wifi = OfflineWifiOnlyContext {
        network_type: prefer_default_network(Some(OfflineNetworkType::Wifi), OfflineNetworkType::Cellular),
        ..ctx
    };
    assert_eq!(wifi_only_action(&wifi), OfflineWifiOnlyAction::Resume);
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum MachineStep {
    Probe { ok: bool, now: f64 },
    LinkLost { now: f64 },
}

#[derive(Deserialize)]
struct MachineInput {
    cfg: OfflineHysteresisConfig,
    start: Option<OfflineHysteresisState>,
    manual: bool,
    steps: Vec<MachineStep>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct MachineAfter {
    outcome: OfflineProbeOutcome,
    shown: OfflineConnectivityState,
    quality: OfflineLinkQuality,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MachineExpected {
    initial: OfflineHysteresisState,
    latency: OfflineHysteresisConfig,
    slow_link_ms: f64,
    steps: Vec<MachineAfter>,
}

#[test]
fn the_machine_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MachineInput, MachineExpected>("offline/connectivity.hysteresis.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected) = (&case.input, &case.expected);
        assert_eq!(INITIAL_HYSTERESIS, expected.initial, "départ");
        assert_eq!(
            (LATENCY_HYSTERESIS, SLOW_LINK_MS),
            (expected.latency, expected.slow_link_ms),
            "latence"
        );
        let mut state = input.start.unwrap_or(INITIAL_HYSTERESIS);
        let steps: Vec<MachineAfter> = input
            .steps
            .iter()
            .map(|step| {
                let outcome = match step {
                    MachineStep::Probe { ok, now } => apply_probe_result(&state, *ok, *now, &input.cfg),
                    MachineStep::LinkLost { now } => apply_link_lost(&state, *now),
                };
                state = outcome.next;
                MachineAfter {
                    outcome,
                    shown: derive_state(input.manual, state.reachable),
                    quality: derive_link_quality(state.reachable),
                }
            })
            .collect();
        assert_eq!(steps, expected.steps, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReducerStep {
    measure: OfflineProbeMeasure,
    now: f64,
    link_down: Option<bool>,
}

#[derive(Deserialize)]
struct ReducerInput {
    cfg: OfflineHysteresisConfig,
    steps: Vec<ReducerStep>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReducerAfter {
    applied: OfflineProbeApplied,
    device_side: bool,
}

#[derive(Deserialize)]
struct ReducerExpected {
    initial: OfflineConnectivityCore,
    steps: Vec<ReducerAfter>,
}

#[test]
fn the_reducer_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ReducerInput, ReducerExpected>("offline/connectivity.reducer.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(INITIAL_CONNECTIVITY_CORE, case.expected.initial, "départ");
        let mut core = INITIAL_CONNECTIVITY_CORE;
        let steps: Vec<ReducerAfter> = case
            .input
            .steps
            .iter()
            .map(|step| {
                let link_down = step.link_down.unwrap_or(false);
                let applied = apply_probe(&core, &step.measure, step.now, &case.input.cfg, link_down);
                core = applied.next;
                ReducerAfter {
                    applied,
                    device_side: is_device_side_reason(core.reason),
                }
            })
            .collect();
        assert_eq!(steps, case.expected.steps, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct LinkExpected {
    #[serde(rename = "type")]
    kind: OfflineNetworkType,
    lost: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreferInput {
    default_network: Option<OfflineNetworkType>,
    reported: OfflineNetworkType,
}

#[test]
fn the_network_rules_match_the_typescript_rules_on_the_shared_cases() {
    let links = parity::load::<OfflineNetworkLinkState, LinkExpected>("offline/connectivity.networkLink.cases.json");
    assert_eq!(links.len(), 180);
    for case in links {
        assert_eq!(
            map_network_type(&case.input),
            case.expected.kind,
            "type — {}",
            case.name
        );
        assert_eq!(is_link_lost(&case.input), case.expected.lost, "perdu — {}", case.name);
    }
    let prefer = parity::load::<PreferInput, OfflineNetworkType>("offline/connectivity.preferNetwork.cases.json");
    assert_eq!(prefer.len(), 30);
    for case in prefer {
        let kept = prefer_default_network(case.input.default_network, case.input.reported);
        assert_eq!(kept, case.expected, "{}", case.name);
    }
    let actions =
        parity::load::<OfflineWifiOnlyContext, OfflineWifiOnlyAction>("offline/connectivity.wifiOnly.cases.json");
    assert_eq!(actions.len(), 80);
    for case in actions {
        assert_eq!(wifi_only_action(&case.input), case.expected, "{}", case.name);
    }
}

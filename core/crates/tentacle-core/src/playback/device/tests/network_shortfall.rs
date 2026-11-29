//! Le réseau mesuré face au besoin du flux.

use serde::Deserialize;

use crate::parity;
use crate::playback::device::*;

#[test]
fn the_network_is_never_blamed_without_a_measure() {
    assert_eq!(network_shortfall(None, Some(8_000_000.0)), None);
    assert_eq!(network_shortfall(Some(4_000_000.0), None), None);
    assert_eq!(network_shortfall(Some(0.0), Some(8_000_000.0)), None);
    assert_eq!(network_shortfall(Some(4_000_000.0), Some(0.0)), None);
}

#[test]
fn a_measure_under_the_need_is_a_shortfall_at_or_over_it_is_not() {
    let shortfall = network_shortfall(Some(4_000_000.0), Some(8_000_000.0));
    assert_eq!(
        shortfall,
        Some(NetworkShortfall {
            measured_bps: 4_000_000.0,
            needed_bps: 8_000_000.0
        })
    );
    assert_eq!(network_shortfall(Some(8_000_000.0), Some(8_000_000.0)), None);
    assert_eq!(network_shortfall(Some(20_000_000.0), Some(8_000_000.0)), None);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShortfallInput {
    measured_bps: Option<f64>,
    needed_bps: Option<f64>,
}

#[test]
fn the_shortfall_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ShortfallInput, Option<NetworkShortfall>>("playback/device.networkShortfall.cases.json");
    assert_eq!(cases.len(), 121);
    for case in cases {
        let shortfall = network_shortfall(case.input.measured_bps, case.input.needed_bps);
        assert_eq!(shortfall, case.expected, "{}", case.name);
    }
}

//! Ce que la PORTE coûte en précision. Le même banc, les mêmes scénarios, les
//! mêmes graines — une fois le moteur lisant le lecteur lui-même (comme
//! aujourd'hui dans le client), une fois à travers la porte (`door_link`).
//!
//! Seuils posés AVANT la première mesure : à travers la porte, l'écart établi
//! moyen ne dépasse pas celui d'aujourd'hui de plus de 5 ms, et la moyenne des
//! pires écarts de plus de 10 ms — dans les deux transports.

use super::door_link::DoorSpec;
use super::precision::SEEDS;
use super::scenarios::{drifting_clocks, shared_scenarios};
use super::world::{Gap, Scenario, Transport, run, run_with};

/// Une traversée de 1 à 8 ms (pont natif, messages JSON), un instantané de routine par seconde.
const DOOR: DoorSpec = DoorSpec {
    latency_min_ms: 1.0,
    latency_max_ms: 8.0,
    snapshot_every_ms: 1_000.0,
};
const MEAN_MARGIN_MS: f64 = 5.0;
const MAX_MARGIN_MS: f64 = 10.0;

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let values: Vec<f64> = values.collect();
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

fn compare(door: DoorSpec) -> Vec<String> {
    let mut scenarios = shared_scenarios();
    scenarios.push((
        "longue séance, horloges qui dérivent en sens opposés",
        drifting_clocks(),
    ));
    let mut failures = Vec::new();
    for (name, scenario) in scenarios {
        for transport in [Transport::Tentacle, Transport::SyncPlay] {
            let runs: Vec<(Gap, Gap)> = (0..SEEDS)
                .map(|k| {
                    let seeded = Scenario {
                        seed: scenario.seed + 1_000 * k,
                        ..scenario.clone()
                    };
                    (run(&seeded, transport), run_with(&seeded, transport, Some(door)))
                })
                .collect();
            let (direct_mean, door_mean) = (
                mean(runs.iter().map(|r| r.0.settled_mean_ms)),
                mean(runs.iter().map(|r| r.1.settled_mean_ms)),
            );
            let (direct_max, door_max) = (
                mean(runs.iter().map(|r| r.0.settled_max_ms)),
                mean(runs.iter().map(|r| r.1.settled_max_ms)),
            );
            let settled: usize = runs.iter().map(|r| r.1.settled_count).sum();
            println!(
                "{name} — {transport:?} : établi moyen {direct_mean:.1} → {door_mean:.1} ms ; moyenne des max {direct_max:.1} → {door_max:.1} ms ({settled} mesures)"
            );
            if settled == 0 {
                failures.push(format!(
                    "{name} — {transport:?} : aucune mesure établie à travers la porte"
                ));
            }
            if door_mean > direct_mean + MEAN_MARGIN_MS {
                failures.push(format!(
                    "{name} — {transport:?} : écart moyen {door_mean:.1} ms contre {direct_mean:.1}"
                ));
            }
            if door_max > direct_max + MAX_MARGIN_MS {
                failures.push(format!(
                    "{name} — {transport:?} : pire écart moyen {door_max:.1} ms contre {direct_max:.1}"
                ));
            }
        }
    }
    failures
}

#[test]
fn through_the_door_two_clients_stay_as_close_as_today() {
    let failures = compare(DOOR);
    assert!(failures.is_empty(), "la porte coûte trop :\n{}", failures.join("\n"));
}

/// Garde du banc lui-même : si le lien n'était pas traversé, une porte lente ne se verrait pas.
/// Relevé à l'écriture (24 graines) : 60 à 120 ms de traversée font passer l'écart établi des
/// gestes de 8,5 à 34 ms ; un instantané de routine toutes les 30 s (au lieu d'une seconde), de
/// 9,8 à 25 ms en régime établi.
#[test]
fn a_slow_door_or_rare_snapshots_are_felt() {
    let (_, gestures) = shared_scenarios().swap_remove(1);
    let gap = |door: Option<DoorSpec>| {
        mean((0..8).map(|k| {
            let seeded = Scenario {
                seed: gestures.seed + 1_000 * k,
                ..gestures.clone()
            };
            run_with(&seeded, Transport::Tentacle, door).settled_mean_ms
        }))
    };
    let today = gap(None);
    let slow = gap(Some(DoorSpec {
        latency_min_ms: 60.0,
        latency_max_ms: 120.0,
        snapshot_every_ms: 1_000.0,
    }));
    let rare = gap(Some(DoorSpec {
        latency_min_ms: 1.0,
        latency_max_ms: 8.0,
        snapshot_every_ms: 30_000.0,
    }));
    assert!(
        slow > today + 10.0,
        "une porte lente ne se voit pas : {today:.1} → {slow:.1} ms"
    );
    assert!(
        rare > today + 5.0,
        "des instantanés rares ne se voient pas : {today:.1} → {rare:.1} ms"
    );
}

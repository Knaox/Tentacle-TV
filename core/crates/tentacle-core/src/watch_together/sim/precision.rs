//! Les MESURES du banc de précision et le critère d'acceptation.
//!
//! Les seuils ont été fixés AVANT la première mesure :
//!
//! (A) le banc reproduit-il « le moteur actuel » ? Sur le canal Tentacle,
//!     mêmes scénarios et mêmes graines que le banc TypeScript (les vrais
//!     crochets) : écart établi moyen à ±(5 ms + 25 %) et maximal à
//!     ±(10 ms + 30 %) de sa mesure.
//! (B) le critère : à scénario, lecteurs et réseau égaux, SyncPlay tient un
//!     écart établi moyen ≤ 1,25 × Tentacle + 5 ms et maximal ≤ 1,25 ×
//!     Tentacle + 10 ms.
//!
//! (B) a d'abord été jugé sur UNE graine par scénario, et a échoué sur celui
//! des gestes (17,5 ms contre une limite de 10,9). La trace a montré deux
//! causes : un défaut de l'adaptateur SyncPlay (corrigé : voir (C)), et un
//! biais d'estimation d'horloge de ~11 ms dû à UN tirage de gigue — le même
//! mécanisme dans les deux transports. Deux systèmes bruités ne se comparent
//! pas sur un tirage : (B) porte désormais sur la MOYENNE de plusieurs
//! graines, avec les mêmes coefficients. Le résultat à une graine reste
//! affiché.
//!
//! (C) non-régression du défaut trouvé : à chaque reprise, les deux lecteurs
//!     sont en pause, à moins de 40 ms de la position convenue (la tolérance
//!     de pré-calage du moteur), et démarrent à moins de 40 ms de l'heure
//!     convenue — sauf le tout premier départ, dont la latence n'est pas
//!     encore mesurée.
//!
//! Le banc Rust et le banc TypeScript partagent leurs modèles et leur suite
//! aléatoire, mais pas l'ordre des minuteries d'une même milliseconde : leurs
//! séries peuvent différer, d'où des tolérances en (A).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::client::Observed;
use super::scenarios::{drifting_clocks, shared_scenarios};
use super::world::{Gap, Scenario, Transport, run};
use crate::parity;

/// Graines jouées par scénario pour le critère (B).
pub(super) const SEEDS: u32 = 24;
/// En dessous, une mesure « établie » ne dit rien (la salle n'a presque pas joué).
const MIN_SETTLED: usize = 8;

#[derive(Serialize, Deserialize)]
struct Reference {
    gap: ReferenceGap,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceGap {
    /// La série du banc TypeScript, en dixièmes de ms.
    samples: Vec<Option<f64>>,
    settled_max_ms: f64,
    settled_mean_ms: f64,
}

fn line(label: &str, gap: &Gap) -> String {
    format!(
        "{label:<10} établi : moyenne {:>6.1} ms, max {:>6.1} ms ({} mesures) ; max absolu {:>9.1} ms",
        gap.settled_mean_ms, gap.settled_max_ms, gap.settled_count, gap.max_ms
    )
}

pub(super) fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let values: Vec<f64> = values.collect();
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

#[test]
fn the_bench_reproduces_the_current_engine_on_the_tentacle_channel() {
    let references = parity::load::<Value, Reference>("watch_together/engine_trace.cases.json");
    let mut failures = Vec::new();
    for (name, scenario) in shared_scenarios() {
        let reference = &references
            .iter()
            .find(|case| case.name == name)
            .expect("scénario de référence absent")
            .expected
            .gap;
        let gap = run(&scenario, Transport::Tentacle);
        // La série elle-même, face à celle du banc TypeScript : où et de combien elles s'écartent.
        let pairs = gap.samples.iter().zip(&reference.samples);
        let one_sided = pairs
            .clone()
            .filter(|(rust, ts)| rust.is_some() != ts.is_some())
            .count();
        let worst = pairs
            .filter_map(|(rust, ts)| Some(((*rust)? - (*ts)? / 10.0).abs()))
            .fold(0.0, f64::max);
        eprintln!("== {name}");
        eprintln!(
            "TypeScript établi : moyenne {:>6.1} ms, max {:>6.1} ms",
            reference.settled_mean_ms, reference.settled_max_ms
        );
        eprintln!("{}", line("Rust", &gap));
        eprintln!(
            "séries : {} mesures, {one_sided} où un seul des deux bancs joue, plus grand écart entre séries {worst:.1} ms",
            gap.samples.len().min(reference.samples.len())
        );
        if gap.settled_count < MIN_SETTLED {
            failures.push(format!("{name} : trop peu de mesures établies ({})", gap.settled_count));
        }
        let mean_slack = 5.0 + 0.25 * reference.settled_mean_ms;
        let max_slack = 10.0 + 0.30 * reference.settled_max_ms;
        if (gap.settled_mean_ms - reference.settled_mean_ms).abs() > mean_slack {
            failures.push(format!(
                "{name} : moyenne {:.1} ms contre {:.1} ms (tolérance {mean_slack:.1})",
                gap.settled_mean_ms, reference.settled_mean_ms
            ));
        }
        if (gap.settled_max_ms - reference.settled_max_ms).abs() > max_slack {
            failures.push(format!(
                "{name} : max {:.1} ms contre {:.1} ms (tolérance {max_slack:.1})",
                gap.settled_max_ms, reference.settled_max_ms
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "le banc ne reproduit pas le moteur actuel :\n{}",
        failures.join("\n")
    );
}

#[test]
fn two_clients_stay_as_close_on_syncplay_as_on_the_tentacle_channel() {
    let mut scenarios = shared_scenarios();
    scenarios.push((
        "longue séance, horloges qui dérivent en sens opposés",
        drifting_clocks(),
    ));
    let mut failures = Vec::new();
    for (name, scenario) in scenarios {
        let runs: Vec<(Gap, Gap)> = (0..SEEDS)
            .map(|k| {
                let seeded = Scenario {
                    seed: scenario.seed + 1_000 * k,
                    ..scenario.clone()
                };
                (run(&seeded, Transport::Tentacle), run(&seeded, Transport::SyncPlay))
            })
            .collect();
        let (tentacle_mean, syncplay_mean) = (
            mean(runs.iter().map(|r| r.0.settled_mean_ms)),
            mean(runs.iter().map(|r| r.1.settled_mean_ms)),
        );
        let (tentacle_max, syncplay_max) = (
            mean(runs.iter().map(|r| r.0.settled_max_ms)),
            mean(runs.iter().map(|r| r.1.settled_max_ms)),
        );
        let worst = |pick: fn(&(Gap, Gap)) -> f64| runs.iter().map(pick).fold(0.0, f64::max);
        // Combien de graines, prises UNE À UNE, dépasseraient la limite (information, pas critère).
        let single_over = runs
            .iter()
            .filter(|(t, s)| s.settled_mean_ms > 1.25 * t.settled_mean_ms + 5.0)
            .count();
        // … et dans l'autre sens : le bruit d'un tirage joue des deux côtés.
        let single_under = runs
            .iter()
            .filter(|(t, s)| t.settled_mean_ms > 1.25 * s.settled_mean_ms + 5.0)
            .count();
        eprintln!("== {name}");
        eprintln!("graine du banc TypeScript :");
        eprintln!("  {}", line("Tentacle", &runs[0].0));
        eprintln!("  {}", line("SyncPlay", &runs[0].1));
        eprintln!(
            "{SEEDS} graines — établi, moyenne des moyennes : Tentacle {tentacle_mean:.1} ms, SyncPlay {syncplay_mean:.1} ms"
        );
        eprintln!(
            "{SEEDS} graines — établi, moyenne des max      : Tentacle {tentacle_max:.1} ms, SyncPlay {syncplay_max:.1} ms"
        );
        eprintln!(
            "{SEEDS} graines — établi, pire max              : Tentacle {:.1} ms, SyncPlay {:.1} ms ; graines hors limite prises une à une : SyncPlay {single_over}, Tentacle {single_under}",
            worst(|r| r.0.settled_max_ms),
            worst(|r| r.1.settled_max_ms)
        );
        let settled: usize = runs.iter().map(|r| r.0.settled_count.min(r.1.settled_count)).sum();
        if settled < MIN_SETTLED * SEEDS as usize {
            failures.push(format!(
                "{name} : trop peu de mesures établies ({settled} sur {SEEDS} graines)"
            ));
        }
        if syncplay_mean > 1.25 * tentacle_mean + 5.0 {
            failures.push(format!(
                "{name} : moyenne SyncPlay {syncplay_mean:.1} ms > {:.1} ms",
                1.25 * tentacle_mean + 5.0
            ));
        }
        if syncplay_max > 1.25 * tentacle_max + 10.0 {
            failures.push(format!(
                "{name} : max SyncPlay {syncplay_max:.1} ms > {:.1} ms",
                1.25 * tentacle_max + 10.0
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "SyncPlay ne tient pas l'écart du canal Tentacle :\n{}",
        failures.join("\n")
    );
}

#[test]
fn at_every_resume_both_players_are_paused_on_the_agreed_position() {
    // Le défaut trouvé par ce banc : en direct, le lecteur qui cale ne recevait pas la pause du
    // groupe ; son moteur poursuivait une salle fantôme et sautait de 1,8 s avant la reprise.
    let (name, scenario) = shared_scenarios().remove(1);
    for transport in [Transport::Tentacle, Transport::SyncPlay] {
        let gap = run(&scenario, transport);
        let mut resumes = 0;
        let mut started = [0_u32; 2];
        for (at, client, observed) in &gap.trace {
            eprintln!("  {transport:?} {at:>7.0} ms  client {client}  {observed:?}");
            match *observed {
                Observed::ResumeReceived { off_ms, paused, .. } => {
                    resumes += 1;
                    assert!(
                        paused,
                        "{name}, {transport:?}, {at} ms : le client {client} reçoit la reprise en lecture"
                    );
                    assert!(
                        off_ms.abs() <= 40.0,
                        "{name}, {transport:?}, {at} ms : le client {client} est à {off_ms:.0} ms de la position"
                    );
                }
                Observed::Started { late_ms, off_ms } => {
                    started[*client] += 1;
                    // Le tout premier départ : la latence de démarrage du lecteur n'est pas encore mesurée.
                    if started[*client] > 1 {
                        assert!(
                            late_ms.abs() <= 40.0,
                            "{name}, {transport:?}, {at} ms : le client {client} démarre à {late_ms:+.0} ms de l'heure"
                        );
                        assert!(
                            off_ms.abs() <= 40.0,
                            "{name}, {transport:?}, {at} ms : le client {client} démarre à {off_ms:+.0} ms de la position"
                        );
                    }
                }
            }
        }
        // Départ, lecture demandée, seek, sauts rapides, calage, pause puis lecture : six reprises, deux clients.
        assert_eq!(resumes, 12, "{name}, {transport:?} : reprises observées");
    }
}

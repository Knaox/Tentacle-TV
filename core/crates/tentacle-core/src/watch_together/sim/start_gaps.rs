//! L'écart de DÉPART entre les deux lecteurs, reprise par reprise — la garde
//! (D) du banc de précision et son diagnostic.

use super::client::Observed;
use super::precision::{SEEDS, mean};
use super::scenarios::shared_scenarios;
use super::world::{Scenario, Transport, run};

/// Par reprise du scénario des gestes, sur toutes les graines : [avance reçue A, B, retard au
/// départ A, B, écart de position, écart de départ résultant] (ms).
fn start_gaps(transport: Transport) -> Vec<Vec<[f64; 6]>> {
    let (_, scenario) = shared_scenarios().remove(1);
    let mut rows: Vec<Vec<[f64; 6]>> = Vec::new();
    for k in 0..SEEDS {
        let gap = run(
            &Scenario {
                seed: scenario.seed + 1_000 * k,
                ..scenario.clone()
            },
            transport,
        );
        let mut leads = [Vec::new(), Vec::new()];
        let mut starts = [Vec::new(), Vec::new()];
        for (_, client, observed) in &gap.trace {
            match *observed {
                Observed::ResumeReceived { lead_ms, .. } => leads[*client].push(lead_ms),
                Observed::Started { late_ms, off_ms } => starts[*client].push((late_ms, off_ms)),
            }
        }
        for index in 0..starts[0].len().min(starts[1].len()) {
            let ((late_a, off_a), (late_b, off_b)) = (starts[0][index], starts[1][index]);
            if rows.len() <= index {
                rows.push(Vec::new());
            }
            let lead = |client: usize| leads[client].get(index).copied().unwrap_or(f64::NAN);
            rows[index].push([
                lead(0),
                lead(1),
                late_a,
                late_b,
                off_a - off_b,
                (off_a - off_b) - (late_a - late_b),
            ]);
        }
    }
    rows
}

/// (D) Garde de non-régression posée APRÈS mesure (ce n'est pas le critère fixé d'avance) :
/// hors du tout premier départ, l'écart de DÉPART moyen entre les deux lecteurs n'est pas plus
/// grand en direct que sur le canal Tentacle, à 2,5 ms près. Elle tient deux décisions de
/// l'adaptateur SyncPlay, trouvées par ce banc : annoncer à Jellyfin le ping qui lui fait
/// appliquer le délai de reprise du serveur Tentacle (sans elle : ~12 ms aux sorties d'attente),
/// et caler le groupe sur la position du lecteur qui met en pause (sans elle : ~27 ms après une
/// pause brève).
#[test]
fn starts_are_as_tight_on_syncplay_as_on_the_tentacle_channel() {
    let after_first = |transport: Transport| -> Vec<f64> {
        start_gaps(transport)
            .iter()
            .skip(1)
            .map(|row| mean(row.iter().map(|values| values[5].abs())))
            .collect()
    };
    let (tentacle, syncplay) = (after_first(Transport::Tentacle), after_first(Transport::SyncPlay));
    eprintln!("écart de départ moyen par reprise (ms) — Tentacle {tentacle:.1?} — SyncPlay {syncplay:.1?}");
    assert_eq!(
        (tentacle.len(), syncplay.len()),
        (5, 5),
        "cinq reprises après le premier départ"
    );
    let (tentacle, syncplay) = (mean(tentacle.into_iter()), mean(syncplay.into_iter()));
    assert!(
        syncplay <= tentacle + 2.5,
        "écart de départ moyen : SyncPlay {syncplay:.1} ms, Tentacle {tentacle:.1} ms"
    );
}

/// Diagnostic (ne juge rien) : la table, reprise par reprise, d'où viennent les écarts de départ.
/// `cargo test -p tentacle-core diagnostic_start_gap -- --ignored --nocapture`
#[test]
#[ignore = "diagnostic : à lancer à la main, il affiche et ne juge rien"]
fn diagnostic_start_gap_by_resume() {
    for transport in [Transport::Tentacle, Transport::SyncPlay] {
        for (index, row) in start_gaps(transport).iter().enumerate() {
            let column = |c: usize| mean(row.iter().map(|values| values[c]));
            eprintln!(
                "  {transport:?} reprise {} : avance reçue A {:>4.0} B {:>4.0} | retard au départ A {:>+5.1} B {:>+5.1} | écart de position {:>+5.1} | |écart de départ| moyen {:>5.1}, pire {:>5.1} ({} graines)",
                index + 1,
                column(0),
                column(1),
                column(2),
                column(3),
                column(4),
                mean(row.iter().map(|values| values[5].abs())),
                row.iter().fold(0.0_f64, |max, values| max.max(values[5].abs())),
                row.len()
            );
        }
    }
}

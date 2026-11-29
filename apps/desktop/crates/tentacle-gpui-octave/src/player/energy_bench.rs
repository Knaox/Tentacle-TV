//! BANC SEULEMENT — la houle liée à la musique se PROUVE sans haut-parleur ni titre sonore (les titres du banc
//! sont silencieux, le Mac est en sourdine) :
//!
//! - `TENTACLE_OCTAVE_LEVEL_SIM` posée : le niveau mesuré par mpv (le filtre de `audio/level.rs`) est REMPLACÉ,
//!   pendant la lecture seulement, par un niveau simulé — quatre secondes calmes, quatre secondes fortes et
//!   battues, en boucle ; la règle du moteur et la mer font le reste, exactement comme avec de la musique ;
//! - `TENTACLE_OCTAVE_BENCH_TRACE` posée : chaque relevé dit son niveau et l'allure rendue, sur la sortie
//!   d'erreur (« octave-banc houle … »), sans adresse ni jeton.
//!
//! Hors banc (`bench::enabled()` faux), rien de tout cela n'existe.

use std::sync::OnceLock;
use std::time::Instant;

use tentacle_gpui_kit::bench;

use super::energy::Drive;

/// La durée d'une phase (calme, puis forte).
const PHASE_SECS: f64 = 4.0;

fn on(name: &str) -> bool {
    bench::enabled() && std::env::var_os(name).is_some()
}

/// Le niveau simulé (dBFS) à `t` secondes : calme autour de −30 dB, puis fort autour de −13 dB avec deux
/// battements par seconde. PUR, testé.
pub fn simulated_db(t: f64) -> f64 {
    let in_cycle = t.rem_euclid(PHASE_SECS * 2.0);
    if in_cycle < PHASE_SECS {
        -30.0 + (t * 1.3).sin()
    } else {
        let beat = (t * std::f64::consts::TAU * 2.0).sin().max(0.0);
        -16.0 + 6.0 * beat
    }
}

/// Le niveau à donner à la règle : le niveau mesuré, ou — au banc, variable posée — le niveau simulé, mais
/// seulement quand le moteur en mesure un (la musique JOUE : en pause, rien).
pub fn level(measured: Option<f64>) -> Option<f64> {
    static SIM: OnceLock<Option<Instant>> = OnceLock::new();
    let start = *SIM.get_or_init(|| on("TENTACLE_OCTAVE_LEVEL_SIM").then(Instant::now));
    match (measured, start) {
        (Some(_), Some(start)) => Some(simulated_db(start.elapsed().as_secs_f64())),
        (measured, _) => measured,
    }
}

/// La trace d'un relevé (banc, `TENTACLE_OCTAVE_BENCH_TRACE`).
pub fn trace(level: Option<f64>, drive: Drive) {
    static TRACE: OnceLock<bool> = OnceLock::new();
    if *TRACE.get_or_init(|| on("TENTACLE_OCTAVE_BENCH_TRACE")) {
        let level = level.map_or_else(|| "aucun".to_owned(), |db| format!("{db:.1}"));
        eprintln!(
            "octave-banc houle niveau={level} vitesse={:.2} amplitude={:.2}",
            drive.rate, drive.amplitude
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_niveau_simule_alterne_un_calme_et_un_fort() {
        let calm: Vec<f64> = (0..40).map(|i| simulated_db(f64::from(i) * 0.1)).collect();
        let loud: Vec<f64> = (40..80).map(|i| simulated_db(f64::from(i) * 0.1)).collect();
        assert!(calm.iter().all(|db| (-31.0..=-29.0).contains(db)));
        assert!(loud.iter().all(|db| (-16.0..=-10.0).contains(db)));
        // Le fort est battu : il monte et redescend.
        assert!(loud.iter().any(|db| *db > -11.0) && loud.iter().any(|db| *db < -15.5));
        // Et la boucle recommence.
        assert!((simulated_db(8.05) - simulated_db(0.05)).abs() < 1.0);
    }

    #[test]
    fn hors_banc_le_niveau_mesure_passe_tel_quel() {
        assert_eq!(level(Some(-23.5)), Some(-23.5));
        assert_eq!(level(None), None);
    }
}

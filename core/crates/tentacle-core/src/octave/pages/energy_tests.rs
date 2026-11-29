//! La règle de l'énergie, transposée de `oceanEnergy.test.ts` ; la parité au chiffre près se rejoue par la
//! porte (`parity_tests.rs`, cas `core/parity/octave/swell-energy.cases.json`).

use super::*;

const STEP: f64 = 200.0;

/// Rejoue des niveaux (une fonction du temps en ms) pendant `ms`, par pas de 200 ms.
fn play(level: impl Fn(f64) -> Option<f64>, ms: f64, from: EnergyState) -> EnergyState {
    let mut state = from;
    let mut at = 0.0;
    while at < ms {
        state = step_energy(state, level(at), STEP);
        at += STEP;
    }
    state
}

fn flat(db: f64) -> impl Fn(f64) -> Option<f64> {
    move |_| Some(db)
}

/// Un titre qui ondule doucement autour de `base` (± 2 dB, période 4 s).
fn wobble(base: f64) -> impl Fn(f64) -> Option<f64> {
    move |t| Some(base + 2.0 * (2.0 * std::f64::consts::PI * t / 4_000.0).sin())
}

#[test]
fn l_energie_neutre_donne_exactement_l_allure_de_toujours() {
    assert_eq!(swell_rate(neutral_energy()), 1.0);
    assert_eq!(drive_of(neutral_energy()).rate, 1.0);
}

#[test]
fn vitesse_et_amplitude_sont_bornees_quoi_qu_il_arrive() {
    assert_eq!(
        [swell_rate(-1.0), swell_rate(0.0), swell_rate(1.0), swell_rate(4.0)],
        [0.5, 0.5, 2.5, 2.5]
    );
    assert_eq!(
        [
            swell_amplitude(-1.0),
            swell_amplitude(0.0),
            swell_amplitude(1.0),
            swell_amplitude(4.0)
        ],
        [0.7, 0.7, 1.5, 1.5]
    );
}

#[test]
fn un_morceau_doux_et_un_morceau_fort_ont_les_memes_pics_pour_le_meme_elan() {
    let quiet = play(flat(-34.0), 12_000.0, energy_start());
    let loud = play(flat(-12.0), 12_000.0, new_track(quiet));
    let quiet_peak = swell_rate(play(flat(-26.0), 600.0, quiet).energy);
    let loud_peak = swell_rate(play(flat(-4.0), 600.0, loud).energy);
    assert!(quiet_peak > 2.0 && loud_peak > 2.0, "{quiet_peak} {loud_peak}");
    assert!((quiet_peak - loud_peak).abs() < 0.45);
}

#[test]
fn les_creux_et_les_pics_d_un_titre_installe_se_sentent() {
    let settled = play(wobble(-20.0), 20_000.0, energy_start());
    let rate = swell_rate(settled.energy);
    assert!(rate > 0.75 && rate < 1.45, "{rate}");
    assert!(swell_rate(play(flat(-11.0), 400.0, settled).energy) > 2.0);
    assert!(swell_rate(play(flat(-30.0), 3_000.0, settled).energy) < 0.7);
}

#[test]
fn attaque_rapide_relachement_plus_lent() {
    let settled = play(flat(-20.0), 20_000.0, energy_start());
    let base = settled.energy;
    let hit = play(flat(-10.0), 200.0, settled);
    assert!((hit.energy - base) / (1.0 - base) > 0.5);
    let top = play(flat(-10.0), 1_000.0, settled);
    let released = play(flat(-20.0), 200.0, top);
    assert!((top.energy - released.energy) / (top.energy - base) < 0.3);
    assert!(play(flat(-20.0), 3_000.0, top).energy - base < 0.1);
}

#[test]
fn un_nouveau_titre_a_sa_moyenne_sans_retombee_de_l_energie() {
    let state = play(flat(-12.0), 12_000.0, energy_start());
    let next = new_track(state);
    assert_eq!(next.mean_db, None);
    assert_eq!(next.energy, state.energy);
}

#[test]
fn sans_mesure_l_etat_ne_bouge_pas_et_un_silence_ne_tire_pas_la_moyenne() {
    let state = play(flat(-20.0), 10_000.0, energy_start());
    assert_eq!(step_energy(state, None, STEP), state);
    assert_eq!(step_energy(state, Some(f64::NAN), STEP), state);
    assert_eq!(play(flat(-120.0), 5_000.0, state).mean_db, state.mean_db);
    assert!(swell_rate(play(flat(-120.0), 3_000.0, state).energy) < 0.6);
}

#[test]
fn un_ecart_de_temps_aberrant_compte_pour_deux_secondes_au_plus() {
    let calm = play(flat(-30.0), 20_000.0, energy_start());
    assert_eq!(
        step_energy(calm, Some(-8.0), 600_000.0),
        step_energy(calm, Some(-8.0), 2_000.0)
    );
}

#[test]
fn on_ne_pousse_qu_un_changement_qui_compte() {
    let drive = |rate, amplitude| SwellDrive { rate, amplitude };
    assert!(!drive_changed(drive(1.0, 1.0), drive(1.02, 1.01)));
    assert!(drive_changed(drive(1.0, 1.0), drive(1.04, 1.0)));
    assert!(!drive_changed(drive(2.0, 1.0), drive(2.05, 1.0)));
}

#[test]
fn un_pas_sans_mesure_garde_l_allure_montree() {
    let shown = SwellDrive {
        rate: 1.8,
        amplitude: 1.3,
    };
    let told = swell_step(None, None, STEP, false, Some(shown));
    assert_eq!((told.drive, told.changed), (shown, false));
    assert_eq!(told.state, energy_start());
    // Un nouveau titre : la moyenne repart, l'énergie reste.
    let heard = play(flat(-12.0), 6_000.0, energy_start());
    let told = swell_step(Some(heard), Some(-12.0), STEP, true, None);
    assert!(told.state.heard_ms <= STEP && told.state.mean_db == Some(-12.0));
}

#[test]
fn un_premier_pas_sans_temps_ecoule_ne_rend_jamais_un_nan() {
    // Le tout premier pas audible d'un titre, sans temps écoulé : la moyenne s'installe, rien d'autre ne bouge.
    let first = step_energy(energy_start(), Some(-47.1), 0.0);
    assert_eq!(first.mean_db, Some(-47.1));
    assert!(first.energy.is_finite() && first.spread_db.is_finite());
    assert_eq!(first.energy, energy_start().energy);
    // Et l'état reste lisible : la suite avance normalement.
    let next = step_energy(first, Some(-30.0), STEP);
    assert!(next.energy.is_finite() && next.spread_db.is_finite() && next.energy > first.energy);
}

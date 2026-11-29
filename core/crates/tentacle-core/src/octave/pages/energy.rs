//! La houle suit l'ÉNERGIE de la musique — `shared/octave/motion/oceanEnergy.ts`, PURE. Un niveau RMS (dBFS)
//! mesuré cinq fois par seconde sur le son qui joue devient une énergie entre 0 et 1, puis une vitesse et une
//! amplitude qu'on SENT (Damien, 26/10 : « si la musique est dynamique, on doit vraiment sentir une
//! accélération ») :
//!
//! - NORMALISÉE sur le titre en cours : l'écart au niveau moyen DU TITRE (moyenne glissante, remise à zéro à
//!   chaque titre), rapporté à sa dispersion (plancher 3,5 dB) ; une petite part de niveau absolu.
//! - RÉACTIVE : attaque ~0,2 s, relâchement ~1 s.
//! - Vitesse de 0,5× à 2,5×, GÉOMÉTRIQUE (×1 au niveau habituel du titre) ; amplitude de 0,7× à 1,5×.
//!
//! Sans mesure (pause, moteur absent), l'état ne bouge pas ; la houle revient à son allure de toujours.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Sous ce niveau : un silence (blanc, fin de titre) — ni énergie absolue, ni moyenne tirée vers le bas.
const FLOOR_DB: f64 = -50.0;
const CEIL_DB: f64 = -8.0;
/// La part du niveau absolu dans l'énergie (le reste : le relatif au titre).
const ABSOLUTE_SHARE: f64 = 0.15;
/// La moyenne et la dispersion du titre suivent ses ~10 dernières secondes.
const MEAN_MS: f64 = 10_000.0;
/// Plancher de la dispersion : un titre très égal ne fait pas danser le bruit de la mesure.
const MIN_SPREAD_DB: f64 = 3.5;
/// À combien d'écarts moyens au-dessus (au-dessous) de la moyenne l'énergie est pleine (nulle).
const FULL_SCALE_SPREADS: f64 = 1.8;
const RISE_MS: f64 = 200.0;
const FALL_MS: f64 = 1_000.0;
const MIN_RATE: f64 = 0.5;
const MAX_RATE: f64 = 2.5;
const MIN_AMPLITUDE: f64 = 0.7;
const MAX_AMPLITUDE: f64 = 1.5;

/// Où en est la houle (`EnergyState`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSwellEnergy")]
pub struct EnergyState {
    /// 0 (mer d'huile) → 1 (houle forte).
    pub energy: f64,
    /// Le niveau moyen du titre (dBFS), `null` avant sa première mesure audible.
    pub mean_db: Option<f64>,
    /// Son écart moyen au niveau moyen (dB).
    pub spread_db: f64,
    /// Depuis combien de temps le titre est mesuré (ms) : la moyenne s'installe vite au début.
    pub heard_ms: f64,
}

/// L'allure d'une houle (`SwellDrive`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSwellDrive")]
pub struct SwellDrive {
    /// Vitesse des animations (×1 : l'allure de toujours).
    pub rate: f64,
    /// Amplitude (hauteur des crêtes).
    pub amplitude: f64,
}

/// L'énergie qui donne exactement l'allure de toujours (vitesse ×1).
pub fn neutral_energy() -> f64 {
    (1.0 / MIN_RATE).ln() / (MAX_RATE / MIN_RATE).ln()
}

/// `ENERGY_START` : la houle avant toute mesure.
pub fn energy_start() -> EnergyState {
    EnergyState {
        energy: neutral_energy(),
        mean_db: None,
        spread_db: MIN_SPREAD_DB * 2.0,
        heard_ms: 0.0,
    }
}

/// La part du chemin parcourue en `dt_ms` par un lissage de constante `tau_ms`. Aucun temps écoulé (le tout
/// premier pas d'un titre, `dt` = 0, donne aussi une constante nulle) : rien ne bouge — jamais `1 - exp(0/0)`, un
/// NaN qui empoisonnait l'état pour tout le titre (et qu'un aller-retour JSON rendait illisible).
fn follow(dt_ms: f64, tau_ms: f64) -> f64 {
    if dt_ms <= 0.0 {
        0.0
    } else if tau_ms <= 0.0 {
        1.0
    } else {
        1.0 - (-dt_ms / tau_ms).exp()
    }
}

/// Un nouveau titre : sa moyenne repart de zéro, l'énergie du moment est gardée (aucune retombée au raccord).
pub fn new_track(state: EnergyState) -> EnergyState {
    EnergyState {
        energy: state.energy,
        ..energy_start()
    }
}

/// Une mesure de plus (`level_db` : `None` ou non finie = pas de mesure, l'état ne bouge pas).
pub fn step_energy(state: EnergyState, level_db: Option<f64>, dt_ms: f64) -> EnergyState {
    let Some(level_db) = level_db.filter(|level| level.is_finite()) else {
        return state;
    };
    // Un écart de temps aberrant (fenêtre endormie, horloge) ne vaut pas plus de deux secondes.
    let dt = if dt_ms <= 0.0 { 0.0 } else { dt_ms.min(2_000.0) };
    let audible = level_db >= FLOOR_DB;
    let (mut mean_db, mut spread_db, mut heard_ms) = (state.mean_db, state.spread_db, state.heard_ms);
    if audible {
        heard_ms += dt;
        // Au début du titre, une moyenne qui s'installe aussi vite que le titre est entendu.
        let k = follow(dt, MEAN_MS.min(dt.max(heard_ms)));
        let mean = match mean_db {
            None => level_db,
            Some(mean) => mean + (level_db - mean) * k,
        };
        mean_db = Some(mean);
        spread_db += ((level_db - mean).abs() - spread_db) * k;
    }
    let spread = MIN_SPREAD_DB.max(spread_db);
    let relative = match mean_db {
        Some(mean) if audible => (0.5 + (level_db - mean) / (2.0 * FULL_SCALE_SPREADS * spread)).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let absolute = ((level_db - FLOOR_DB) / (CEIL_DB - FLOOR_DB)).clamp(0.0, 1.0);
    let target = ABSOLUTE_SHARE * absolute + (1.0 - ABSOLUTE_SHARE) * relative;
    let tau = if target > state.energy { RISE_MS } else { FALL_MS };
    EnergyState {
        energy: state.energy + (target - state.energy) * follow(dt, tau),
        mean_db,
        spread_db,
        heard_ms,
    }
}

/// `Math.round(n * 100) / 100` du TypeScript (l'arrondi au plus proche, la moitié vers le haut).
fn round2(n: f64) -> f64 {
    (n * 100.0 + 0.5).floor() / 100.0
}

/// La vitesse : 0,5× → 2,5×, géométrique (×1 à l'énergie neutre).
pub fn swell_rate(energy: f64) -> f64 {
    round2(MIN_RATE * (MAX_RATE / MIN_RATE).powf(energy.clamp(0.0, 1.0)))
}

/// L'amplitude (hauteur des crêtes) : 0,7× → 1,5×.
pub fn swell_amplitude(energy: f64) -> f64 {
    round2(MIN_AMPLITUDE + (MAX_AMPLITUDE - MIN_AMPLITUDE) * energy.clamp(0.0, 1.0))
}

/// `NEUTRAL_DRIVE` : l'allure de toujours.
pub const NEUTRAL_DRIVE: SwellDrive = SwellDrive {
    rate: 1.0,
    amplitude: 1.0,
};

pub fn drive_of(energy: f64) -> SwellDrive {
    SwellDrive {
        rate: swell_rate(energy),
        amplitude: swell_amplitude(energy),
    }
}

/// Vaut-il la peine de pousser ce nouvel état (3 % de vitesse, ou 0,02 d'amplitude) ?
pub fn drive_changed(a: SwellDrive, b: SwellDrive) -> bool {
    (a.rate - b.rate).abs() >= 0.03 * a.rate || (a.amplitude - b.amplitude).abs() >= 0.02
}

/// Ce que la porte rend d'un pas (`swellEnergy`) : l'état d'après, l'allure, et si elle vaut d'être poussée.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSwellTold")]
pub struct SwellTold {
    pub state: EnergyState,
    pub drive: SwellDrive,
    /// L'allure diffère assez de `shown` (celle que l'écran montre) pour être poussée.
    pub changed: bool,
}

/// Un pas de la houle : un nouveau titre d'abord (`new_track`), puis la mesure ; sans mesure, l'allure montrée
/// reste (`shown`).
pub fn swell_step(
    state: Option<EnergyState>,
    level_db: Option<f64>,
    dt_ms: f64,
    track_changed: bool,
    shown: Option<SwellDrive>,
) -> SwellTold {
    let before = state.unwrap_or_else(energy_start);
    let before = if track_changed { new_track(before) } else { before };
    let state = step_energy(before, level_db, dt_ms);
    let shown = shown.unwrap_or(NEUTRAL_DRIVE);
    let measured = level_db.is_some_and(f64::is_finite);
    let drive = if measured { drive_of(state.energy) } else { shown };
    SwellTold {
        state,
        drive,
        changed: drive_changed(drive, shown),
    }
}

#[cfg(test)]
#[path = "energy_tests.rs"]
mod tests;

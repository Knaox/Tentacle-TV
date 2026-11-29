//! La CORRECTION DE DÉRIVE d'un lecteur en séance — la décision seule, sans
//! lecteur ni horloge. Pendant de `player/driftController.ts` (shared).
//!
//! Un contrôleur proportionnel : `vitesse = 1 − dérive / τ`, bornée à ±5 %.
//! En avance (dérive > 0), on ralentit ; en retard, on accélère. Une zone
//! morte (`engage_s`) évite de courir après le bruit de mesure, une
//! hystérésis (`settle_s` < `engage_s`) évite de battre. Au-delà de
//! `WT_DRIFT_HARD_S`, ou si la douceur n'a rien résorbé à temps, on saute. En
//! pause, la vitesse revient à 1 et seul un écart franc se recale.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::constants::{
    WT_DRIFT_HARD_S, WT_DRIFT_PAUSED_S, WT_DRIFT_TAU_S, WT_RATE_MAX_DEV, WT_RATE_STEP, WT_SOFT_CORRECTION_TIMEOUT_MS,
};
use super::js_num::{js_max, js_min, js_round, to_fixed_3};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DriftInput {
    /// Position du lecteur − position de la salle (secondes, > 0 = en avance).
    pub drift_s: f64,
    pub paused: bool,
    /// Vitesse actuellement appliquée au lecteur.
    pub current_rate: f64,
    /// Zone morte d'engagement et de relâchement (secondes, settle < engage).
    pub engage_s: f64,
    pub settle_s: f64,
    /// Depuis combien de temps une correction douce court (ms), rien sinon.
    pub correcting_for_ms: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DriftSeek {
    None,
    /// Sauter à la position de la salle (plus l'avance de seek).
    Hard,
    /// Se recaler en pause, exactement.
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DriftDecision {
    /// Vitesse à appliquer (1 = normale).
    pub rate: f64,
    pub seek: DriftSeek,
}

/// La vitesse proportionnelle à la dérive, bornée et arrondie au pas.
pub fn proportional_rate(drift_s: f64) -> f64 {
    let deviation = js_max(-WT_RATE_MAX_DEV, js_min(WT_RATE_MAX_DEV, drift_s / WT_DRIFT_TAU_S));
    let rate = 1.0 - deviation;
    // Une vitesse doit se comparer, et se dédupliquer, à l'égalité stricte.
    to_fixed_3(js_round(rate / WT_RATE_STEP) * WT_RATE_STEP)
}

pub fn decide_drift(input: &DriftInput) -> DriftDecision {
    let abs = input.drift_s.abs();
    if input.paused {
        let seek = if abs > WT_DRIFT_PAUSED_S {
            DriftSeek::Paused
        } else {
            DriftSeek::None
        };
        return DriftDecision { rate: 1.0, seek };
    }
    if abs >= WT_DRIFT_HARD_S {
        return DriftDecision {
            rate: 1.0,
            seek: DriftSeek::Hard,
        };
    }
    let stuck = input
        .correcting_for_ms
        .is_some_and(|elapsed| elapsed > WT_SOFT_CORRECTION_TIMEOUT_MS);
    if stuck && abs > input.settle_s {
        return DriftDecision {
            rate: 1.0,
            seek: DriftSeek::Hard,
        };
    }
    let engaged = input.current_rate != 1.0;
    if abs > input.engage_s || (engaged && abs > input.settle_s) {
        return DriftDecision {
            rate: proportional_rate(input.drift_s),
            seek: DriftSeek::None,
        };
    }
    DriftDecision {
        rate: 1.0,
        seek: DriftSeek::None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[test]
    fn the_rate_is_bounded_and_snapped_to_its_step() {
        assert_eq!(proportional_rate(0.15), 0.95);
        assert_eq!(proportional_rate(-9.0), 1.05);
        assert_eq!(proportional_rate(0.0), 1.0);
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<DriftInput, Value>("watch_together/drift.cases.json");
        assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
        for case in cases {
            let got = serde_json::to_value(decide_drift(&case.input)).unwrap();
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}

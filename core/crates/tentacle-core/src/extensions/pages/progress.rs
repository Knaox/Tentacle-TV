//! La progression qui AVANCE SEULE entre deux relevés de l'extension (une
//! arrivée, un transfert) : avec `etaSec` et `at`, la part qui reste se
//! remplit au rythme annoncé — jamais en recul, jamais au-delà de 99,5 %
//! (seul le relevé suivant dit « fini »). Une règle : l'app ne calcule rien,
//! elle demande les valeurs de tout ce qu'elle montre, une fois par seconde.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::extensions::views::ViewProgress;

/// Le plafond d'une progression extrapolée.
pub const PROGRESS_CEILING: f64 = 0.995;

/// La valeur à montrer à `now_ms` ; `None` : indéterminée.
pub fn progress_at(progress: &ViewProgress, now_ms: f64) -> Option<f64> {
    let value = progress.value?;
    let (Some(eta), Some(at)) = (progress.eta_sec, progress.at) else {
        return Some(value);
    };
    if value >= PROGRESS_CEILING || eta <= 0.0 {
        return Some(value);
    }
    let elapsed = ((now_ms - at) / 1000.0).max(0.0);
    let share = (elapsed / eta).min(1.0);
    Some((value + (1.0 - value) * share).min(PROGRESS_CEILING).max(value))
}

/// Ce que l'app demande : les progressions qu'elle montre, et l'heure.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewProgressQuery")]
pub struct ProgressQuery {
    pub items: Vec<ViewProgress>,
    pub now_ms: f64,
}

/// Les valeurs, dans l'ordre demandé.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewProgressValues")]
pub struct ProgressValues {
    pub values: Vec<Option<f64>>,
}

pub fn progress_values(query: &ProgressQuery) -> ProgressValues {
    ProgressValues {
        values: query
            .items
            .iter()
            .take(500)
            .map(|item| progress_at(item, query.now_ms))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extensions::views::ViewTone;

    fn progress(value: Option<f64>, eta: Option<f64>, at: Option<f64>) -> ViewProgress {
        ViewProgress {
            value,
            label: None,
            tone: ViewTone::Neutral,
            eta_sec: eta,
            at,
        }
    }

    #[test]
    fn a_timed_progress_fills_what_remains_at_the_announced_pace() {
        let start = 1_000_000.0;
        let half = progress(Some(0.5), Some(100.0), Some(start));
        assert_eq!(progress_at(&half, start), Some(0.5));
        assert_eq!(progress_at(&half, start + 50_000.0), Some(0.75));
        assert_eq!(progress_at(&half, start + 500_000.0), Some(PROGRESS_CEILING));
        // Une horloge en retard sur le relevé ne fait jamais reculer.
        assert_eq!(progress_at(&half, start - 10_000.0), Some(0.5));
    }

    #[test]
    fn without_pace_or_value_nothing_moves() {
        assert_eq!(progress_at(&progress(Some(0.3), None, None), 9e12), Some(0.3));
        assert_eq!(progress_at(&progress(None, Some(10.0), Some(0.0)), 9e12), None);
        assert_eq!(
            progress_at(&progress(Some(0.999), Some(10.0), Some(0.0)), 9e12),
            Some(0.999)
        );
        assert_eq!(progress_at(&progress(Some(0.2), Some(0.0), Some(0.0)), 9e12), Some(0.2));
    }
}

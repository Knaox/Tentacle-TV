//! Les STATISTIQUES prêtes à afficher : ce que la page lit de la réponse du
//! serveur (`/api/stats/me`, relayée telle quelle) — le rythme, le profil de
//! spectateur, les niveaux de la grille, l'échelle de la frise. Portage de
//! `viewingStats/` (shared), à parité.

pub mod badges;
pub mod format;
pub mod frieze;
#[cfg(test)]
mod frieze_tests;
pub mod page;
pub mod posters;
pub mod rhythm;
pub mod sheet;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use badges::{BADGES_MAX, BadgeInput, ViewerBadge, viewer_badges};
use rhythm::{Axis, RhythmInsight, analyze_rhythm, heat_level, nice_axis};

/// Un nombre écrit comme JavaScript l'écrit (`String(1990)` : « 1990 », sans « .0 »).
pub(crate) fn number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatsInsight {
    pub rhythm: RhythmInsight,
    pub badges: Vec<ViewerBadge>,
    /// Le niveau (0 à 4) de chaque case de la grille jour × heure.
    pub heat: Vec<f64>,
    /// L'échelle de la frise, en heures.
    pub timeline_axis: Axis,
    /// L'année en couleurs : ses colonnes, et les titres qui les teintent.
    pub frieze: Option<frieze::Frieze>,
}

/// La lecture d'une réponse de `/api/stats/me` ; `tz_offset_minutes` : le décalage de l'appareil (Paris l'été : 120).
pub fn insight_of(stats: &Value, tz_offset_minutes: i32) -> StatsInsight {
    let grid: Vec<f64> = stats["rhythm"]["grid"]
        .as_array()
        .map(|cells| cells.iter().map(|cell| cell.as_f64().unwrap_or(0.0)).collect())
        .unwrap_or_default();
    let rhythm = analyze_rhythm(&grid);
    let input: BadgeInput = serde_json::from_value(stats.clone()).unwrap_or_default();
    let max = grid.iter().copied().fold(0.0, f64::max);
    let hours: f64 = stats["timeline"]["buckets"]
        .as_array()
        .map(|buckets| {
            buckets
                .iter()
                .map(|bucket| {
                    (bucket["measuredSeconds"].as_f64().unwrap_or(0.0)
                        + bucket["estimatedSeconds"].as_f64().unwrap_or(0.0))
                        / 3600.0
                })
                .fold(0.0, f64::max)
        })
        .unwrap_or(0.0);
    StatsInsight {
        badges: viewer_badges(&input, BADGES_MAX, &rhythm),
        heat: grid.iter().map(|value| heat_level(*value, max)).collect(),
        timeline_axis: nice_axis(hours, 4.0),
        frieze: frieze::Frieze::of(stats, tz_offset_minutes),
        rhythm,
    }
}

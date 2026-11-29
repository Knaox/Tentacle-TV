//! Le RYTHME d'un spectateur — portage de `viewingStats/habits.ts` et
//! `insights.ts` (shared) : les parts des moments de la journée, du week-end,
//! des soirées et des matins ; le jour et l'heure les plus regardés ; le niveau
//! d'une case de la grille ; l'échelle « ronde » d'un axe en heures.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const HOURS: usize = 24;
const DAYS: usize = 7;
/// Samedi et dimanche : les deux dernières lignes de la grille (lundi en tête).
const WEEKEND_FIRST_DAY: usize = 5;
pub const HEAT_LEVELS: f64 = 4.0;

/// Les moments de la journée, en heures locales : [début, fin) — la nuit court jusqu'à 5 h le lendemain.
const DAYPARTS: [(&str, f64, f64); 4] = [
    ("morning", 5.0, 12.0),
    ("afternoon", 12.0, 18.0),
    ("evening", 18.0, 23.0),
    ("night", 23.0, 29.0),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "StatsDayparts")]
pub struct Dayparts {
    pub morning: f64,
    pub afternoon: f64,
    pub evening: f64,
    pub night: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsRhythmInsight")]
pub struct RhythmInsight {
    pub total_seconds: f64,
    pub top_weekday: Option<u32>,
    pub top_hour: Option<u32>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub top_daypart: Option<crate::wire::FixedStr>,
    pub dayparts: Dayparts,
    pub weekend_share: f64,
    pub late_share: f64,
    pub early_share: f64,
}

fn in_daypart(hour: f64, from: f64, to: f64) -> bool {
    (hour >= from && hour < to) || (hour + 24.0 >= from && hour + 24.0 < to)
}

fn argmax(values: &[f64]) -> Option<u32> {
    let mut at: Option<usize> = None;
    for (index, value) in values.iter().enumerate() {
        if *value > 0.0 && at.is_none_or(|best| *value > values[best]) {
            at = Some(index);
        }
    }
    at.map(|index| index as u32)
}

/// La lecture du rythme : `grid` = 168 cases, lundi 0 h en tête.
pub fn analyze_rhythm(grid: &[f64]) -> RhythmInsight {
    let mut by_hour = [0.0_f64; HOURS];
    let mut by_day = [0.0_f64; DAYS];
    let (mut total, mut weekend) = (0.0, 0.0);
    for (index, seconds) in grid.iter().enumerate() {
        by_hour[index % HOURS] += seconds;
        if let Some(day) = by_day.get_mut(index / HOURS) {
            *day += seconds;
        }
        if index / HOURS >= WEEKEND_FIRST_DAY {
            weekend += seconds;
        }
        total += seconds;
    }
    let share = |pick: &dyn Fn(f64) -> bool| -> f64 {
        if total > 0.0 {
            by_hour.iter().enumerate().fold(0.0, |sum, (hour, seconds)| {
                sum + if pick(hour as f64) { *seconds } else { 0.0 }
            }) / total
        } else {
            0.0
        }
    };
    let part = |index: usize| share(&|hour| in_daypart(hour, DAYPARTS[index].1, DAYPARTS[index].2));
    let dayparts = Dayparts {
        morning: part(0),
        afternoon: part(1),
        evening: part(2),
        night: part(3),
    };
    let values = [dayparts.morning, dayparts.afternoon, dayparts.evening, dayparts.night];
    // `reduce` de gauche à droite : à égalité, le premier moment de la journée garde la place.
    let top_daypart = (total > 0.0).then(|| {
        let mut best = 0;
        for index in 1..values.len() {
            if values[index] > values[best] {
                best = index;
            }
        }
        DAYPARTS[best].0
    });
    RhythmInsight {
        total_seconds: total,
        top_weekday: argmax(&by_day),
        top_hour: argmax(&by_hour),
        top_daypart,
        weekend_share: if total > 0.0 { weekend / total } else { 0.0 },
        late_share: share(&|hour| hour >= 22.0 || hour < 5.0),
        early_share: share(&|hour| (5.0..10.0).contains(&hour)),
        dayparts,
    }
}

/// Niveau d'une case de la grille, de 0 (rien) à 4 (le maximum).
pub fn heat_level(value: f64, max: f64) -> f64 {
    if value <= 0.0 || max <= 0.0 {
        return 0.0;
    }
    ((value / max) * HEAT_LEVELS).ceil().clamp(1.0, HEAT_LEVELS)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "StatsAxis")]
pub struct Axis {
    pub max: f64,
    pub step: f64,
    pub ticks: Vec<f64>,
}

/// Une échelle « ronde » : le maximum arrondi à un pas de 1, 2, 2,5 ou 5 × 10ⁿ, et ses graduations.
pub fn nice_axis(max_value: f64, target_ticks: f64) -> Axis {
    if max_value.is_nan() || max_value <= 0.0 {
        return Axis {
            max: 1.0,
            step: 1.0,
            ticks: vec![0.0, 1.0],
        };
    }
    let rough = max_value / target_ticks;
    let magnitude = 10_f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * magnitude)
        .find(|step| *step >= rough)
        .unwrap_or(10.0 * magnitude);
    let max = (max_value / step - 1e-9).ceil() * step;
    let mut ticks = Vec::new();
    let mut value = 0.0;
    while value <= max + step / 2.0 {
        ticks.push((value * 1000.0).round() / 1000.0);
        value += step;
    }
    Axis { max, step, ticks }
}

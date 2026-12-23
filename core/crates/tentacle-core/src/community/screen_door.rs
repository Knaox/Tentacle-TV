//! Sur la porte : les mises en forme et les calculs de la page des statistiques, pour une rangée ou
//! un graphique que `stats` ne rend pas déjà prêt. Par lot.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::stats_view::format::{StatsLocale, format_percent, format_watch_time};
use super::stats_view::rhythm::{Axis, RhythmInsight, analyze_rhythm, heat_level, nice_axis};

/// Des parts et des temps écrits, dans l'ordre demandé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatsTexts {
    pub percents: Vec<String>,
    pub watch_times: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum CommunityScreenIntent {
    /// Des parts (0 à 1) en pourcentages, et des secondes en temps de visionnage.
    StatsTexts {
        lang: String,
        #[serde(default)]
        shares: Vec<f64>,
        #[serde(default)]
        seconds: Vec<f64>,
    },
    /// Le rythme d'une grille jour × heure (168 cases, lundi 0 h en tête).
    StatsRhythm { grid: Vec<f64> },
    /// Le niveau (0 à 4) de chaque valeur, face au maximum.
    StatsHeat { values: Vec<f64>, max: f64 },
    /// L'échelle « ronde » d'un axe.
    StatsAxis { max_value: f64, target_ticks: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum CommunityScreenAnswer {
    StatsTexts(StatsTexts),
    StatsRhythm(Box<RhythmInsight>),
    StatsHeat(Vec<f64>),
    StatsAxis(Axis),
}

pub fn handle(intent: CommunityScreenIntent) -> CommunityScreenAnswer {
    use CommunityScreenAnswer as A;
    use CommunityScreenIntent as I;
    match intent {
        I::StatsTexts { lang, shares, seconds } => {
            let locale = StatsLocale::of(&lang);
            A::StatsTexts(StatsTexts {
                percents: shares.into_iter().map(|share| format_percent(share, locale)).collect(),
                watch_times: seconds
                    .into_iter()
                    .map(|time| format_watch_time(time, locale))
                    .collect(),
            })
        }
        I::StatsRhythm { grid } => A::StatsRhythm(Box::new(analyze_rhythm(&grid))),
        I::StatsHeat { values, max } => A::StatsHeat(values.into_iter().map(|value| heat_level(value, max)).collect()),
        I::StatsAxis {
            max_value,
            target_ticks,
        } => A::StatsAxis(nice_axis(max_value, target_ticks)),
    }
}

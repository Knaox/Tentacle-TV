//! Ce que la porte rend de « Combien de temps avez-vous ? » (`discovery.timeBudget`) : les titres du plus court au
//! plus long, les crans de la glissière, et pour chacun combien de titres tiennent. Un client n'a rien à
//! compter pendant que le doigt glisse.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::pick::{Pick, fitting, minutes_text};
use super::read::{Ask, time_budget};
use super::scale::{MARKS, TOP, stop_of, stops};
use super::{NEAR_THE_END, TIME_BUDGET_STORAGE_KEY, kept_minutes};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TimeBudgetIntent {
    /// Les titres de la soirée. `suggested` : les titres de la bibliothèque que la page recommande, dans
    /// l'ordre ; `long` : le doigt a passé `longFrom`, les films fleuves viennent avec.
    TimeBudget {
        #[serde(default)]
        suggested: Vec<String>,
        #[serde(default)]
        long: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Le temps choisi reste sur l'appareil.
    TimeBudgetKeep {
        #[ts(type = "number")]
        minutes: i64,
    },
}

/// Un cran de la glissière.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimeBudgetStop {
    #[ts(type = "number")]
    pub minutes: i64,
    /// Le même, écrit : « 1 h 40 ».
    pub text: String,
    /// Combien de titres tiennent : les premiers de la liste.
    pub fits: usize,
    /// Le bout : ce temps, ou n'importe lequel au-delà.
    pub endless: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimeBudgetView {
    pub picks: Vec<Pick>,
    pub stops: Vec<TimeBudgetStop>,
    /// Le cran du temps gardé.
    pub kept: usize,
    /// Le cran d'où les films fleuves se demandent.
    pub long_from: usize,
    /// Les crans qui portent un repère écrit.
    pub marks: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum TimeBudgetAnswer {
    TimeBudget(TimeBudgetView),
    TimeBudgetKeep(bool),
}

fn view(picks: Vec<Pick>, kept: i64) -> TimeBudgetView {
    let stops = stops()
        .into_iter()
        .map(|minutes| TimeBudgetStop {
            minutes,
            text: minutes_text(minutes),
            fits: if minutes >= TOP {
                picks.len()
            } else {
                fitting(&picks, minutes)
            },
            endless: minutes >= TOP,
        })
        .collect();
    TimeBudgetView {
        picks,
        stops,
        kept: stop_of(kept as f32),
        long_from: stop_of(NEAR_THE_END),
        marks: MARKS.iter().map(|mark| stop_of(*mark as f32)).collect(),
    }
}

pub async fn handle(context: &CoreContext, intent: TimeBudgetIntent) -> Result<TimeBudgetAnswer, Refusal> {
    let store = &context.services.store;
    Ok(match intent {
        TimeBudgetIntent::TimeBudget {
            suggested,
            long,
            image_sizes,
        } => {
            // Un temps illisible n'empêche rien : une heure quarante.
            let kept = kept_minutes(store.get(TIME_BUDGET_STORAGE_KEY).await.ok().flatten().as_deref());
            let ask = Ask {
                suggested,
                // Le temps gardé est déjà près du bout : ils sont là d'emblée.
                long: long || kept as f32 >= NEAR_THE_END,
                image_sizes,
            };
            TimeBudgetAnswer::TimeBudget(view(time_budget(context, ask).await?, kept))
        }
        TimeBudgetIntent::TimeBudgetKeep { minutes } => {
            store
                .set(TIME_BUDGET_STORAGE_KEY, &minutes.to_string())
                .await
                .map_err(|error| Refusal(error.code()))?;
            TimeBudgetAnswer::TimeBudgetKeep(true)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::pick::Source;
    use super::*;

    #[test]
    fn each_stop_says_how_many_titles_fit_and_the_last_one_takes_them_all() {
        let pick = |minutes: i64| Pick {
            id: minutes.to_string(),
            name: String::new(),
            episode: None,
            poster: None,
            minutes,
            text: String::new(),
            started: false,
            source: Source::Library,
        };
        let view = view(vec![pick(12), pick(95), pick(280)], 100);
        let fits = |minutes: i64| {
            view.stops
                .iter()
                .find(|stop| stop.minutes == minutes)
                .map(|stop| stop.fits)
        };
        assert_eq!(
            (fits(10), fits(15), fits(100), fits(210)),
            (Some(0), Some(1), Some(2), Some(2))
        );
        let last = view.stops.last().expect("un bout");
        assert_eq!((last.fits, last.endless), (3, true));
        assert_eq!(view.stops[view.kept].minutes, 100);
        assert_eq!(view.stops[view.long_from].minutes, 165);
        assert_eq!(view.marks.len(), 6);
    }
}

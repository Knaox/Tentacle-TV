//! Quand on regarde : le temps en couleurs, et la semaine en douze colonnes de deux heures.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::dates::{step, tick, weekday};
use super::{Writer, number, rows, say};
use crate::community::stats_view::frieze::Frieze;
use crate::community::stats_view::rhythm::RhythmInsight;
use crate::text::said::Said;

const HOURS: usize = 24;
const SLOT_HOURS: usize = 2;
/// Une petite affiche : assez pour en tirer sa couleur.
const TINY: (u32, u32) = (96, 60);

/// Une colonne de la frise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetStep {
    pub key: String,
    /// De 0 à 1, face à la plus haute.
    pub height: f64,
    /// L'affiche du titre qui y pèse le plus : elle la teinte.
    pub picture: Option<String>,
    /// « samedi 26 sept. », à dire à la suite.
    pub day: Vec<Said>,
    /// « 3 h 05 », ou qu'on n'a rien regardé.
    pub time: Said,
    /// Les titres qu'on y a finis de voir.
    pub names: String,
    /// Son repère au pied, si elle en porte un.
    pub tick: Option<Said>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetFrieze {
    pub title: Said,
    pub note: Said,
    pub steps: Vec<SheetStep>,
    /// Celle qu'on montre d'abord.
    pub first: usize,
    /// Le temps sans date fiable, qui n'est nulle part sur la frise.
    pub undated: Option<Said>,
}

/// Deux heures d'un jour de la semaine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetSlot {
    /// De 0 à 1, face à la plus vive.
    pub level: f64,
    pub time: Said,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetRhythm {
    /// « Surtout le vendredi, vers 21 h ».
    pub title: Said,
    pub note: Option<Said>,
    /// Lundi en tête, douze cases par jour ; vide : rien n'est mesuré.
    pub week: Vec<Vec<SheetSlot>>,
}

fn time_or_nothing(writer: &Writer<'_>, seconds: f64) -> Said {
    if seconds > 0.0 {
        Said::text(writer.duration(seconds))
    } else {
        say("noViewing")
    }
}

pub(super) fn frieze(writer: &Writer<'_>, frieze: &Frieze) -> SheetFrieze {
    let unit = frieze.unit;
    let top = frieze.columns.iter().map(|column| column.seconds()).fold(1.0, f64::max);
    let steps = frieze.columns.iter().map(|column| {
        let main = column.main_title().and_then(|title| frieze.titles.get(title));
        let named = column.bands.iter().filter_map(|band| frieze.titles.get(band.title));
        SheetStep {
            key: column.key.clone(),
            height: column.seconds() / top,
            picture: main.and_then(|title| (writer.poster)(&title.id, None, TINY.0, TINY.1)),
            day: step(unit, &column.key),
            time: time_or_nothing(writer, column.seconds()),
            names: named.map(|title| title.name.as_str()).collect::<Vec<_>>().join(", "),
            tick: column.labelled.then(|| tick(unit, &column.key)),
        }
    });
    let unit = crate::playback::problems::wire_name(&unit);
    let year = writer.stats["period"] == "year";
    SheetFrieze {
        title: say(if year { "friezeTitle_year" } else { "friezeTitle" }),
        note: say(&format!("friezeHint_{unit}")),
        steps: steps.collect(),
        first: frieze.peak.unwrap_or(frieze.columns.len().saturating_sub(1)),
        undated: (frieze.undated > 0.0)
            .then(|| say("activityUndated").with("duration", writer.duration(frieze.undated))),
    }
}

pub(super) fn week(writer: &Writer<'_>, insight: &RhythmInsight) -> SheetRhythm {
    if insight.total_seconds <= 0.0 {
        return SheetRhythm {
            title: say("rhythmTitle"),
            note: Some(say("rhythmEmpty")),
            week: Vec::new(),
        };
    }
    let grid: Vec<f64> = rows(&writer.stats["rhythm"]["grid"]).map(number).collect();
    let slots: Vec<f64> = grid.chunks(SLOT_HOURS).map(|hours| hours.iter().sum()).collect();
    let top = slots.iter().copied().fold(1.0, f64::max);
    let slot = |seconds: &f64| SheetSlot {
        level: seconds / top,
        time: time_or_nothing(writer, *seconds),
    };
    let title = match (insight.top_weekday, insight.top_hour) {
        (Some(day), Some(hour)) => say("rhythmInsight")
            .with("weekday", weekday(day))
            .with("hour", f64::from(hour)),
        _ => say("rhythmTitle"),
    };
    let moment = insight.top_daypart;
    SheetRhythm {
        title,
        note: moment.map(|part| say("rhythmDaypart").with("daypart", say(&format!("daypart_{part}")))),
        week: slots
            .chunks(HOURS / SLOT_HOURS)
            .map(|day| day.iter().map(slot).collect())
            .collect(),
    }
}

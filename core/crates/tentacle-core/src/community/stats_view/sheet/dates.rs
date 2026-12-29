//! Un jour, un mois, un pas de la frise, en phrases : les noms viennent des traductions.

use super::{Writer, say};
use crate::community::stats_view::frieze::{Unit, local_day};
use crate::text::calendar::days_from_civil;
use crate::text::said::Said;

struct Key {
    year: i64,
    /// De 0 (janvier) à 11.
    month: Option<u32>,
    day: Option<u32>,
}

fn read(key: &str) -> Key {
    let mut parts = key.split('-').map(|part| part.parse::<i64>().unwrap_or(0));
    let year = parts.next().unwrap_or(0);
    let month = parts.next().filter(|month| (1..=12).contains(month));
    let day = parts.next().filter(|day| (1..=31).contains(day));
    Key {
        year,
        month: month.map(|month| month as u32 - 1),
        day: day.map(|day| day as u32),
    }
}

/// « AAAA-MM-JJ » : « 26 sept. », avec l'année sur demande. « AAAA-MM » : « septembre 2026 ».
pub(super) fn day(key: &str, with_year: bool) -> Said {
    let at = read(key);
    let month = at.month.unwrap_or(0);
    let year = at.year as f64;
    match at.day {
        None => say("dateMonth")
            .with("month", say(&format!("month_{month}")))
            .with("year", year),
        Some(day) => say(if with_year { "dateDayYear" } else { "dateDay" })
            .with("day", f64::from(day))
            .with("month", say(&format!("monthShort_{month}")))
            .with("year", year),
    }
}

impl Writer<'_> {
    /// Un instant ISO, au jour de l'appareil.
    pub(super) fn iso_day(&self, iso: &str, with_year: bool) -> Option<Said> {
        Some(day(&local_day(iso, self.offset_minutes)?, with_year))
    }
}

/// Lundi : 0.
pub(super) fn weekday(index: u32) -> Said {
    say(&format!("weekday_{index}"))
}

/// Le repère au pied d'une colonne : « 26 », « sept. », « 2026 ».
pub(super) fn tick(unit: Unit, key: &str) -> Said {
    let at = read(key);
    match unit {
        Unit::Day => Said::text(at.day.map(|day| day.to_string()).unwrap_or_default()),
        Unit::Month => say(&format!("monthShort_{}", at.month.unwrap_or(0))),
        Unit::Year => Said::text(at.year.to_string()),
    }
}

/// Une colonne, en entier : « samedi », « 26 sept. » ; « septembre 2026 » ; « 2026 ». À dire à la suite.
pub(super) fn step(unit: Unit, key: &str) -> Vec<Said> {
    let at = read(key);
    match (unit, at.month, at.day) {
        (Unit::Day, Some(month), Some(day_of_month)) => {
            // Le 1er janvier 1970 était un jeudi.
            let days = days_from_civil(at.year, month + 1, day_of_month);
            vec![weekday((days + 3).rem_euclid(7) as u32), day(key, false)]
        }
        (Unit::Year, ..) => vec![Said::text(at.year.to_string())],
        _ => vec![day(key.get(..7).unwrap_or(key), false)],
    }
}

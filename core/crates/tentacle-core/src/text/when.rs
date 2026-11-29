//! LES DATES DE L'APP — « 29 sept. 2026 », « 29 sept., 13:48 », « 29 septembre 2026 à 13:48 »,
//! « 29/09/2026 », « 13:48 » — telles qu'`Intl.DateTimeFormat` les écrit en français et en anglais
//! (`fr`, `en` : les deux langues de l'app). Une seule règle pour toutes les apps : le bureau GPUI en
//! avait neuf copies (administration, notifications, statistiques, Octave, réglages, jumelage,
//! calendrier des extensions) et le moteur dix calendriers privés — audit H-10 de la vague 4H.
//!
//! Le moteur n'a pas de fuseau : l'hôte donne son DÉCALAGE (minutes à ajouter à l'heure UTC, `+60`
//! à Paris l'hiver, celui de l'instant écrit). La parité se fait contre `Intl` de Node
//! (`core/parity/text/when.cases.json`) ; l'anglais est celui des États-Unis (`en` d'`Intl`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::calendar::{CivilTime, civil_from_days, civil_time, days_from_civil};

/// Une façon d'écrire un instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhenStyle")]
pub enum WhenStyle {
    /// `{ day: "numeric", month: "short", year: "numeric" }` — « 29 sept. 2026 » / « Sep 29, 2026 ».
    Day,
    /// `{ day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }` — « 29 sept., 13:48 » /
    /// « Sep 29, 01:48 PM ».
    Moment,
    /// `{ dateStyle: "long", timeStyle: "short" }` — « 29 septembre 2026 à 13:48 » /
    /// « September 29, 2026 at 1:48 PM ».
    Long,
    /// `toLocaleDateString()` — « 29/09/2026 » / « 9/29/2026 ».
    Numeric,
    /// `{ hour: "2-digit", minute: "2-digit" }` — « 13:48 » / « 01:48 PM ».
    Clock,
    /// `{ month: "long", year: "numeric" }` — « septembre 2026 » / « September 2026 ».
    MonthYear,
    /// `{ dateStyle: "long" }` — « 29 septembre 2026 » / « September 29, 2026 ».
    DayLong,
    /// `{ day: "numeric", month: "long" }` — « 29 septembre » / « September 29 ».
    DayMonth,
    /// `{ day: "numeric", month: "short" }` — « 29 sept. » / « Sep 29 ».
    DayMonthShort,
    /// `{ weekday: "short", day: "numeric", month: "short" }` — « mar. 29 sept. » / « Tue, Sep 29 ».
    WeekdayDay,
}

const FR_SHORT: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];
const EN_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const FR_LONG: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const EN_LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Le nom court d'un mois (1 à 12) — « sept. » / « Sep ».
pub fn month_short(month: u32, french: bool) -> &'static str {
    let names = if french { &FR_SHORT } else { &EN_SHORT };
    names[(month.clamp(1, 12) - 1) as usize]
}

/// Le nom long d'un mois (1 à 12) — « septembre » / « September ».
pub fn month_long(month: u32, french: bool) -> &'static str {
    let names = if french { &FR_LONG } else { &EN_LONG };
    names[(month.clamp(1, 12) - 1) as usize]
}

const FR_WEEKDAYS: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const EN_WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// L'heure sur 12 en anglais : (heure, « AM » ou « PM »).
fn twelve(hour: u32) -> (u32, &'static str) {
    match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    }
}

/// `true` pour le français (`fr`, `fr-FR`…), sinon l'anglais — les deux langues de l'app.
pub fn is_french(lang: &str) -> bool {
    lang.get(..2).is_some_and(|head| head.eq_ignore_ascii_case("fr"))
}

/// Un instant (ms depuis l'époque), écrit dans `style`, à l'heure de l'appareil (`offset_minutes`).
pub fn format_when(at_ms: f64, offset_minutes: i32, lang: &str, style: WhenStyle) -> String {
    write(civil_time(at_ms, offset_minutes), is_french(lang), style)
}

/// Un JOUR « AAAA-MM-JJ » (une date sans heure : un calendrier, une sortie, un instantané), écrit dans
/// `style` — sans fuseau, c'est le jour dit. `None` si le texte n'est pas une date valide (l'appelant
/// le dit alors tel quel). Les styles à heure y lisent minuit.
pub fn format_day_text(ymd: &str, lang: &str, style: WhenStyle) -> Option<String> {
    let mut parts = ymd.get(..10)?.split('-');
    let year: i64 = parts.next().filter(|part| part.len() == 4)?.parse().ok()?;
    let month: u32 = parts.next().filter(|part| part.len() == 2)?.parse().ok()?;
    let day: u32 = parts.next().filter(|part| part.len() == 2)?.parse().ok()?;
    let days = days_from_civil(year, month, day);
    // Un « 2026-02-30 » n'est pas un jour : il ne revient pas à lui-même.
    (civil_from_days(days) == (year, month, day)).then(|| {
        write(
            CivilTime {
                year,
                month,
                day,
                hour: 0,
                minute: 0,
            },
            is_french(lang),
            style,
        )
    })
}

/// Le jour de la semaine d'un jour civil, 0 = lundi.
fn weekday(year: i64, month: u32, day: u32) -> usize {
    // Le 1970-01-01 était un jeudi (3).
    (days_from_civil(year, month, day) + 3).rem_euclid(7) as usize
}

fn write(at: CivilTime, fr: bool, style: WhenStyle) -> String {
    let CivilTime {
        year,
        month,
        day,
        hour,
        minute,
    } = at;
    let (h12, half) = twelve(hour);
    match (style, fr) {
        (WhenStyle::Day, true) => format!("{day} {} {year}", month_short(month, fr)),
        (WhenStyle::Day, false) => format!("{} {day}, {year}", month_short(month, fr)),
        (WhenStyle::Moment, true) => format!("{day} {}, {hour:02}:{minute:02}", month_short(month, fr)),
        (WhenStyle::Moment, false) => format!("{} {day}, {h12:02}:{minute:02} {half}", month_short(month, fr)),
        (WhenStyle::Long, true) => format!("{day} {} {year} à {hour:02}:{minute:02}", month_long(month, fr)),
        (WhenStyle::Long, false) => format!("{} {day}, {year} at {h12}:{minute:02} {half}", month_long(month, fr)),
        (WhenStyle::Numeric, true) => format!("{day:02}/{month:02}/{year}"),
        (WhenStyle::Numeric, false) => format!("{month}/{day}/{year}"),
        (WhenStyle::Clock, true) => format!("{hour:02}:{minute:02}"),
        (WhenStyle::Clock, false) => format!("{h12:02}:{minute:02} {half}"),
        (WhenStyle::MonthYear, _) => format!("{} {year}", month_long(month, fr)),
        (WhenStyle::DayLong, true) => format!("{day} {} {year}", month_long(month, fr)),
        (WhenStyle::DayLong, false) => format!("{} {day}, {year}", month_long(month, fr)),
        (WhenStyle::DayMonth, true) => format!("{day} {}", month_long(month, fr)),
        (WhenStyle::DayMonth, false) => format!("{} {day}", month_long(month, fr)),
        (WhenStyle::DayMonthShort, true) => format!("{day} {}", month_short(month, fr)),
        (WhenStyle::DayMonthShort, false) => format!("{} {day}", month_short(month, fr)),
        (WhenStyle::WeekdayDay, true) => {
            let name = FR_WEEKDAYS[weekday(year, month, day)];
            format!("{name} {day} {}", month_short(month, fr))
        }
        (WhenStyle::WeekdayDay, false) => {
            let name = EN_WEEKDAYS[weekday(year, month, day)];
            format!("{name}, {} {day}", month_short(month, fr))
        }
    }
}

#[cfg(test)]
#[path = "when_tests.rs"]
mod tests;

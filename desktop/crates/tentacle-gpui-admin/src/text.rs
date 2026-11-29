//! Les mots communs des pages : l'âge relatif (`formatAgo`), d'après ce que le moteur a mesuré, et
//! les dates des cartes (`formatDay`, `formatMoment` de `compatPresentation.ts`) à l'heure de
//! l'appareil.
use tentacle_client::NotificationAgo;
use tentacle_gpui_kit::i18n;

/// « À l'instant », « Il y a 3 min », « Il y a 2h », « Il y a 4j » ; au-delà d'une semaine, la date.
pub fn ago_text(ago: &NotificationAgo) -> String {
    let count = |value: f64| format!("{value}");
    match ago {
        NotificationAgo::Now => i18n::tr("common:timeJustNow"),
        NotificationAgo::Minutes { count: n } => i18n::tr_with("common:timeMinutesAgo", &[("mins", count(*n))]),
        NotificationAgo::Hours { count: n } => i18n::tr_with("common:timeHoursAgo", &[("hours", count(*n))]),
        NotificationAgo::Days { count: n } => i18n::tr_with("common:timeDaysAgo", &[("days", count(*n))]),
        NotificationAgo::Date { at } => short_date(*at),
    }
}

const FR_SHORT: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];
const EN_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Le jour civil et l'heure d'un instant, décalé de `tz` minutes : (année, mois 1-12, jour, heure, minute).
fn civil(at_ms: f64, tz: i32) -> (i64, usize, i64, i64, i64) {
    let local = (at_ms / 60_000.0).floor() as i64 + i64::from(tz);
    let days = local.div_euclid(1440);
    let minutes = local.rem_euclid(1440);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month as usize, day, minutes / 60, minutes % 60)
}

fn tz() -> i32 {
    tentacle_gpui_kit::device::tz_offset_minutes()
}

fn french() -> bool {
    matches!(i18n::current_lang(), i18n::Lang::Fr)
}

/// `toLocaleDateString()` : le jour civil de l'appareil.
fn short_date(at_ms: f64) -> String {
    let (year, month, day, ..) = civil(at_ms, tz());
    if french() {
        format!("{day:02}/{month:02}/{year}")
    } else {
        format!("{month}/{day}/{year}")
    }
}

/// `{ day, month: "short", year }` : « 29 sept. 2026 » / « Sep 29, 2026 ».
fn day_text(at_ms: f64, tz: i32, fr: bool) -> String {
    let (year, month, day, ..) = civil(at_ms, tz);
    if fr {
        format!("{day} {} {year}", FR_SHORT[month - 1])
    } else {
        format!("{} {day}, {year}", EN_SHORT[month - 1])
    }
}

/// `{ day, month: "short", hour: "2-digit", minute: "2-digit" }` : « 29 sept., 13:48 » /
/// « Sep 29, 01:48 PM ».
fn moment_text(at_ms: f64, tz: i32, fr: bool) -> String {
    let (_, month, day, hour, minute) = civil(at_ms, tz);
    if fr {
        format!("{day} {}, {hour:02}:{minute:02}", FR_SHORT[month - 1])
    } else {
        let (h12, half) = match hour {
            0 => (12, "AM"),
            1..=11 => (hour, "AM"),
            12 => (12, "PM"),
            _ => (hour - 12, "PM"),
        };
        format!("{} {day}, {h12:02}:{minute:02}\u{202f}{half}", EN_SHORT[month - 1])
    }
}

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

/// `{ dateStyle: "long", timeStyle: "short" }` : « 24 novembre 2026 à 07:40 » / « November 24, 2026 at 7:40 AM ».
fn long_text(at_ms: f64, tz: i32, fr: bool) -> String {
    let (year, month, day, hour, minute) = civil(at_ms, tz);
    if fr {
        format!("{day} {} {year} à {hour:02}:{minute:02}", FR_LONG[month - 1])
    } else {
        let (h12, half) = match hour {
            0 => (12, "AM"),
            1..=11 => (hour, "AM"),
            12 => (12, "PM"),
            _ => (hour - 12, "PM"),
        };
        format!(
            "{} {day}, {year} at {h12}:{minute:02}\u{202f}{half}",
            EN_LONG[month - 1]
        )
    }
}

/// `toLocaleString(…, { dateStyle: "long", timeStyle: "short" })` d'un instant en millisecondes.
pub fn format_long(at_ms: f64) -> String {
    long_text(at_ms, tz(), french())
}

/// `formatDay` : une date ISO lue en jour ; illisible, elle se dit telle quelle.
pub fn format_day(iso: &str) -> String {
    tentacle_client::iso_date_ms(iso).map_or_else(|| iso.to_owned(), |ms| day_text(ms as f64, tz(), french()))
}

/// `formatMoment` : une date ISO lue à la minute ; illisible, elle se dit telle quelle.
pub fn format_moment(iso: &str) -> String {
    tentacle_client::iso_date_ms(iso).map_or_else(|| iso.to_owned(), |ms| moment_text(ms as f64, tz(), french()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-09-29T11:48:00Z
    const AT: f64 = 1_790_682_480_000.0;

    #[test]
    fn a_day_in_both_languages_and_across_midnight() {
        assert_eq!(day_text(AT, 0, true), "29 sept. 2026");
        assert_eq!(day_text(AT, 0, false), "Sep 29, 2026");
        // Treize heures plus tard à l'est : le lendemain.
        assert_eq!(day_text(AT, 13 * 60, true), "30 sept. 2026");
        assert_eq!(day_text(AT, -12 * 60, true), "28 sept. 2026");
    }

    #[test]
    fn a_moment_to_the_minute() {
        assert_eq!(moment_text(AT, 120, true), "29 sept., 13:48");
        assert_eq!(moment_text(AT, 120, false), "Sep 29, 01:48\u{202f}PM");
        assert_eq!(
            moment_text(AT - 11.0 * 3_600_000.0, 0, false),
            "Sep 29, 12:48\u{202f}AM"
        );
        assert_eq!(long_text(AT, 120, true), "29 septembre 2026 à 13:48");
        assert_eq!(long_text(AT, 0, false), "September 29, 2026 at 11:48\u{202f}AM");
    }
}

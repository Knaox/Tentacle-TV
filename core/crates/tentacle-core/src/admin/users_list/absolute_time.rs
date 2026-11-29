//! La date complète d'un « il y a… » (`absoluteTime` de `userListModel.ts` :
//! `Intl.DateTimeFormat`, `dateStyle: "long"`, `timeStyle: "short"`) — « 15
//! octobre 2026 à 20:05 », « October 15, 2026 at 8:05 PM ». L'heure est
//! LOCALE par le décalage que donne l'appareil (celui d'aujourd'hui : une
//! date de l'autre côté d'un changement d'heure peut s'écarter d'une heure).

const FR_MONTHS: [&str; 12] = [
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
const EN_MONTHS: [&str; 12] = [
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

/// Le jour civil (année, mois 1-12, jour) d'un nombre de jours depuis 1970-01-01.
fn civil_from_days(days: i64) -> (i64, usize, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month as usize, day)
}

const FR_DAYS: [&str; 7] = ["jeudi", "vendredi", "samedi", "dimanche", "lundi", "mardi", "mercredi"];
const EN_DAYS: [&str; 7] = [
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
];
const FR_SHORT: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];

/// Les morceaux locaux d'un instant : (année, mois 1-12, jour, heure, minute, jour depuis 1970).
fn local_parts(ms: i64, tz_offset_minutes: i32) -> (i64, usize, i64, i64, i64, i64) {
    let local = ms + i64::from(tz_offset_minutes) * 60_000;
    let days = local.div_euclid(86_400_000);
    let minutes = local.rem_euclid(86_400_000) / 60_000;
    let (year, month, day) = civil_from_days(days);
    (year, month, day, minutes / 60, minutes % 60, days)
}

fn english_time(hour: i64, minute: i64) -> String {
    let (h12, half) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{h12}:{minute:02}\u{202f}{half}")
}

/// `dateStyle: "medium"` + `timeStyle: "short"` : « 15 nov. 2026, 17:30 », « Nov 15, 2026, 5:30 PM ».
pub fn medium_date_time(ms: i64, locale: &str, tz_offset_minutes: i32) -> String {
    let (year, month, day, hour, minute, _) = local_parts(ms, tz_offset_minutes);
    if locale.to_ascii_lowercase().starts_with("fr") {
        format!("{day} {} {year}, {hour:02}:{minute:02}", FR_SHORT[month - 1])
    } else {
        format!(
            "{} {day}, {year}, {}",
            &EN_MONTHS[month - 1][..3],
            english_time(hour, minute)
        )
    }
}

/// `{ day: "numeric", month: "short", year: "numeric" }` : « 29 sept. 2026 » / « Sep 29, 2026 ».
pub fn medium_date(ms: i64, locale: &str, tz_offset_minutes: i32) -> String {
    let (year, month, day, ..) = local_parts(ms, tz_offset_minutes);
    if locale.to_ascii_lowercase().starts_with("fr") {
        format!("{day} {} {year}", FR_SHORT[month - 1])
    } else {
        format!("{} {day}, {year}", &EN_MONTHS[month - 1][..3])
    }
}

/// `dateStyle: "full"` + `timeStyle: "short"` : « dimanche 15 novembre 2026 à 17:30 ».
pub fn full_date_time(ms: i64, locale: &str, tz_offset_minutes: i32) -> String {
    let (year, month, day, hour, minute, days) = local_parts(ms, tz_offset_minutes);
    let weekday = days.rem_euclid(7) as usize;
    if locale.to_ascii_lowercase().starts_with("fr") {
        format!(
            "{} {day} {} {year} à {hour:02}:{minute:02}",
            FR_DAYS[weekday],
            FR_MONTHS[month - 1]
        )
    } else {
        format!(
            "{}, {} {day}, {year} at {}",
            EN_DAYS[weekday],
            EN_MONTHS[month - 1],
            english_time(hour, minute)
        )
    }
}

pub fn absolute_time(ms: i64, locale: &str, tz_offset_minutes: i32) -> String {
    let local = ms + i64::from(tz_offset_minutes) * 60_000;
    let days = local.div_euclid(86_400_000);
    let minutes = local.rem_euclid(86_400_000) / 60_000;
    let (year, month, day) = civil_from_days(days);
    let (hour, minute) = (minutes / 60, minutes % 60);
    if locale.to_ascii_lowercase().starts_with("fr") {
        format!("{day} {} {year} à {hour:02}:{minute:02}", FR_MONTHS[month - 1])
    } else {
        let (h12, half) = match hour {
            0 => (12, "AM"),
            1..=11 => (hour, "AM"),
            12 => (12, "PM"),
            _ => (hour - 12, "PM"),
        };
        format!(
            "{} {day}, {year} at {h12}:{minute:02}\u{202f}{half}",
            EN_MONTHS[month - 1]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::absolute_time;

    #[test]
    fn writes_the_long_date_and_the_short_time() {
        // 2026-10-15T18:05:00Z, Paris en heure d'été (UTC+2).
        let at = 1792087500000;
        assert_eq!(absolute_time(at, "fr", 120), "15 octobre 2026 à 20:05");
        assert_eq!(absolute_time(at, "en", 120), "October 15, 2026 at 8:05\u{202f}PM");
        assert_eq!(absolute_time(at, "en", -1080), "October 15, 2026 at 12:05\u{202f}AM");
        assert_eq!(absolute_time(0, "fr", 0), "1 janvier 1970 à 00:00");
        // 2026-11-15T16:30:00Z, Paris en heure d'hiver.
        let sunday = 1_794_760_200_000;
        assert_eq!(super::medium_date_time(sunday, "fr", 60), "15 nov. 2026, 17:30");
        assert_eq!(
            super::medium_date_time(sunday, "en", 60),
            "Nov 15, 2026, 5:30\u{202f}PM"
        );
        assert_eq!(
            super::full_date_time(sunday, "fr", 60),
            "dimanche 15 novembre 2026 à 17:30"
        );
        assert_eq!(
            super::full_date_time(sunday, "en", 60),
            "Sunday, November 15, 2026 at 5:30\u{202f}PM"
        );
    }
}

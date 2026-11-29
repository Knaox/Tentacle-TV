//! « dans 3 jours », « hier », « il y a 2 heures » : `Intl.RelativeTimeFormat` en `numeric: "auto"`, FR et EN.

use super::{DAY, HOUR, MINUTE};

/// « dans 3 jours », « hier », « il y a 2 heures » (`relativeTime` de `inviteFormat.ts`) ; `None` sous la minute.
pub fn signed_relative(target: i64, now: i64, locale: &str) -> Option<String> {
    let diff = target - now;
    if diff.abs() < MINUTE {
        return None;
    }
    let round = |value: f64| value.round() as i64;
    let minutes = round(diff as f64 / MINUTE as f64);
    let hours = round(diff as f64 / HOUR as f64);
    let days = round(diff as f64 / DAY as f64);
    let months = round(days as f64 / 30.4375);
    let (count, unit) = match () {
        _ if minutes.abs() < 60 => (minutes, 0),
        _ if hours.abs() < 24 => (hours, 1),
        _ if days.abs() < 45 => (days, 2),
        _ if months.abs() < 12 => (months, 3),
        _ => (round(days as f64 / 365.25), 4),
    };
    Some(if locale.to_ascii_lowercase().starts_with("fr") {
        french(count, unit)
    } else {
        english(count, unit)
    })
}

fn french(count: i64, unit: usize) -> String {
    let special = match (unit, count) {
        (2, 1) => Some("demain"),
        (2, 2) => Some("après-demain"),
        (2, -1) => Some("hier"),
        (2, -2) => Some("avant-hier"),
        (3, 1) => Some("le mois prochain"),
        (3, -1) => Some("le mois dernier"),
        (4, 1) => Some("l’année prochaine"),
        (4, -1) => Some("l’année dernière"),
        _ => None,
    };
    if let Some(text) = special {
        return text.to_owned();
    }
    let n = count.abs();
    let plural = n > 1;
    let word = match unit {
        0 => {
            if plural {
                "minutes"
            } else {
                "minute"
            }
        }
        1 => {
            if plural {
                "heures"
            } else {
                "heure"
            }
        }
        2 => {
            if plural {
                "jours"
            } else {
                "jour"
            }
        }
        3 => "mois",
        _ => {
            if plural {
                "ans"
            } else {
                "an"
            }
        }
    };
    if count > 0 {
        format!("dans {n} {word}")
    } else {
        format!("il y a {n} {word}")
    }
}

fn english(count: i64, unit: usize) -> String {
    let special = match (unit, count) {
        (2, 1) => Some("tomorrow"),
        (2, -1) => Some("yesterday"),
        (3, 1) => Some("next month"),
        (3, -1) => Some("last month"),
        (4, 1) => Some("next year"),
        (4, -1) => Some("last year"),
        _ => None,
    };
    if let Some(text) = special {
        return text.to_owned();
    }
    let n = count.abs();
    let word = ["minute", "hour", "day", "month", "year"][unit];
    let s = if n == 1 { "" } else { "s" };
    if count > 0 {
        format!("in {n} {word}{s}")
    } else {
        format!("{n} {word}{s} ago")
    }
}

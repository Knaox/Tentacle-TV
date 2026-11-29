//! Les MISES EN FORME des statistiques — portage de `viewingStats/format.ts`
//! (shared), écrites à la main comme lui : le français espace les milliers et
//! le signe % (espaces insécables fines), l'anglais met une virgule et colle le %.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const NARROW_NBSP: &str = "\u{202f}";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StatsLocale {
    #[default]
    Fr,
    En,
}

impl StatsLocale {
    /// « fr » pour toute langue française, « en » sinon.
    pub fn of(language: &str) -> Self {
        if language.to_lowercase().starts_with("fr") {
            Self::Fr
        } else {
            Self::En
        }
    }
}

/// `toFixed(decimals)` d'un nombre positif : à égalité exacte, l'entier le PLUS GRAND (Rust, lui,
/// arrondirait au pair). On lit l'écriture décimale longue, puis on arrondit à la main.
fn fixed(value: f64, decimals: usize) -> String {
    let long = format!("{:.*}", decimals + 30, value);
    let (head, tail) = long.split_at(long.len() - 30);
    let up = tail.as_bytes()[0] >= b'5';
    if !up {
        return head.trim_end_matches('.').to_owned();
    }
    // Ajoute une unité au dernier chiffre gardé, en propageant la retenue.
    let mut digits: Vec<u8> = head.trim_end_matches('.').bytes().collect();
    let mut index = digits.len();
    loop {
        if index == 0 {
            digits.insert(0, b'1');
            break;
        }
        index -= 1;
        match digits[index] {
            b'.' => continue,
            b'9' => digits[index] = b'0',
            digit => {
                digits[index] = digit + 1;
                break;
            }
        }
    }
    String::from_utf8(digits).unwrap_or_default()
}

/// 1284 → « 1 284 » / « 1,284 » ; 2.5 avec une décimale → « 2,5 » / « 2.5 ».
pub fn format_number(value: f64, locale: StatsLocale, decimals: usize) -> String {
    let text = fixed(value.abs(), decimals);
    let (int, frac) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(int, frac)| (int, Some(frac)));
    let separator = if locale == StatsLocale::Fr { NARROW_NBSP } else { "," };
    let digits: Vec<char> = int.chars().collect();
    let mut grouped = String::new();
    for (index, digit) in digits.iter().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push_str(separator);
        }
        grouped.push(*digit);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    match frac {
        Some(frac) => format!(
            "{sign}{grouped}{}{frac}",
            if locale == StatsLocale::Fr { "," } else { "." }
        ),
        None => format!("{sign}{grouped}"),
    }
}

/// `Math.round` de JavaScript : la moitié vers +∞.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// 0.324 → « 32 % » / « 32% » ; une part non nulle sous 1 % → « < 1 % ».
pub fn format_percent(share: f64, locale: StatsLocale) -> String {
    let pct = js_round(share * 100.0);
    let sep = if locale == StatsLocale::Fr { NARROW_NBSP } else { "" };
    if share > 0.0 && pct == 0.0 {
        return format!("< 1{sep}%");
    }
    format!("{}{sep}%", pct as i64)
}

/// « 2 j 4 h », « 3 h 20 » (« 3 h 20 min »), « 45 min » ; jamais de secondes.
pub fn format_watch_time(seconds: f64, locale: StatsLocale) -> String {
    if seconds <= 0.0 {
        return "0 min".to_owned();
    }
    if seconds < 60.0 {
        return "< 1 min".to_owned();
    }
    let total_minutes = (seconds.max(0.0) / 60.0).floor() as i64;
    let total_hours = total_minutes / 60;
    let (days, hours, minutes) = (total_hours / 24, total_hours % 24, total_minutes % 60);
    let day_unit = if locale == StatsLocale::Fr { "j" } else { "d" };
    if days > 0 {
        return if hours > 0 {
            format!("{days} {day_unit} {hours} h")
        } else {
            format!("{days} {day_unit}")
        };
    }
    if hours > 0 {
        if minutes == 0 {
            return format!("{hours} h");
        }
        return if locale == StatsLocale::Fr {
            format!("{hours} h {minutes:02}")
        } else {
            format!("{hours} h {minutes} min")
        };
    }
    format!("{minutes} min")
}

fn plural_count(value: f64, locale: StatsLocale) -> f64 {
    match locale {
        StatsLocale::Fr => {
            if value < 2.0 {
                1.0
            } else {
                2.0
            }
        }
        StatsLocale::En => {
            if value == 1.0 {
                1.0
            } else {
                2.0
            }
        }
    }
}

/// Le chiffre du héros et son unité (traduite côté client, au pluriel voulu par `count`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "StatsHeroFigure")]
pub struct HeroFigure {
    pub value: String,
    /// `hours` ou `minutes`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub unit: crate::wire::FixedStr,
    pub count: f64,
}

pub fn hero_figure(seconds: f64, locale: StatsLocale) -> HeroFigure {
    let hours = seconds / 3600.0;
    if hours >= 10.0 {
        let whole = hours.floor();
        return HeroFigure {
            value: format_number(whole, locale, 0),
            unit: "hours",
            count: plural_count(whole, locale),
        };
    }
    if hours >= 1.0 {
        let tenth = (hours * 10.0).floor() / 10.0;
        let decimals = if tenth.fract() == 0.0 { 0 } else { 1 };
        return HeroFigure {
            value: format_number(tenth, locale, decimals),
            unit: "hours",
            count: plural_count(tenth, locale),
        };
    }
    let minutes = (seconds / 60.0).floor();
    HeroFigure {
        value: format_number(minutes, locale, 0),
        unit: "minutes",
        count: plural_count(minutes, locale),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    struct Input {
        kind: String,
        value: f64,
        decimals: usize,
        locale: StatsLocale,
    }

    #[test]
    fn matches_the_typescript_rules_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("community/stats-format.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let Input {
                kind,
                value,
                decimals,
                locale,
            } = &case.input;
            let got = match kind.as_str() {
                "number" => json!(format_number(*value, *locale, *decimals)),
                "percent" => json!(format_percent(*value, *locale)),
                "time" => json!(format_watch_time(*value, *locale)),
                _ => json!(hero_figure(*value, *locale)),
            };
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }
}

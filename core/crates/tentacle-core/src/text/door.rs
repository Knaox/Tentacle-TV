//! Ce que la porte rend des FORMATS partagés (`text.*`) : dates écrites, horloges d'un média,
//! calendrier civil, nombres. Un client qui n'est pas en Rust les demande PAR LOT — tous les
//! libellés d'un écran en une demande, jamais un aller-retour par ligne. Le bureau, lui, appelle
//! les mêmes fonctions pendant le dessin (`tentacle_core::text`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::calendar::{CivilTime, civil_from_days, civil_time, days_from_civil};
use super::clock::{media_clock, media_clock_ms};
use super::measure::{DurationStyle, duration_text, rate_text, size_or_unknown};
use super::when::{WhenStyle, format_day_text, format_when, is_french, month_long, month_short};
use crate::family::iso_date::js_date_parse;
use crate::playback::js_number::js_number_string;

/// Un instant et le décalage de l'appareil à cet instant (minutes à ajouter à l'heure UTC).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InstantAsk {
    pub at_ms: f64,
    #[serde(default)]
    pub offset_minutes: i32,
}

/// Un instant à écrire, et comment.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhenAsk {
    #[serde(flatten)]
    #[ts(flatten)]
    pub instant: InstantAsk,
    pub style: WhenStyle,
}

/// Un jour « AAAA-MM-JJ » à écrire, et comment.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DayTextAsk {
    pub day: String,
    pub style: WhenStyle,
}

/// Une durée à écrire, en millisecondes, et comment.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DurationAsk {
    pub ms: f64,
    pub style: DurationStyle,
}

/// Un jour du calendrier (`month` : 1 à 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CivilDay {
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

/// Les noms des mois, de janvier à décembre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MonthNames {
    /// « sept. » / « Sep ».
    pub short: Vec<String>,
    /// « septembre » / « September ».
    pub long: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TextIntent {
    /// Des positions et des durées en SECONDES : « 1:05:09 », « 4:07 ».
    MediaClocks {
        seconds: Vec<f64>,
    },
    /// Les mêmes depuis des MILLISECONDES ; `null` (durée encore inconnue) : « –:–– ».
    MediaClocksMs {
        ms: Vec<Option<f64>>,
    },
    /// Des instants écrits dans la langue de l'app.
    WhenTexts {
        lang: String,
        items: Vec<WhenAsk>,
    },
    /// Des jours sans heure écrits dans la langue de l'app ; `null` : ce n'est pas un jour.
    DayTexts {
        lang: String,
        items: Vec<DayTextAsk>,
    },
    /// Des durées écrites dans la langue de l'app ; `null` : elle ne se compte pas.
    DurationTexts {
        lang: String,
        items: Vec<DurationAsk>,
    },
    /// Des tailles en octets : « 4,8 Go », « 710 Mo » ; inconnue (`null`) : « Taille inconnue ».
    SizeTexts {
        lang: String,
        bytes: Vec<Option<i64>>,
    },
    /// Des débits en octets par seconde : « 3 Mo/s » ; `null` : rien n'avance.
    RateTexts {
        lang: String,
        #[serde(rename = "bytesPerSecond")]
        bytes_per_second: Vec<Option<f64>>,
    },
    MonthNames {
        lang: String,
    },
    /// Des instants lus au calendrier de l'appareil.
    CivilTimes {
        items: Vec<InstantAsk>,
    },
    /// Des jours comptés depuis le 1970-01-01, au calendrier ; `null` : hors des dates de JavaScript.
    CivilDays {
        days: Vec<i64>,
    },
    /// L'inverse : des jours du calendrier, comptés depuis le 1970-01-01.
    DayNumbers {
        dates: Vec<CivilDay>,
    },
    /// Des dates ISO lues (`Date.parse`), en millisecondes ; `null` : illisible.
    ParsedDates {
        values: Vec<String>,
    },
    /// Des nombres écrits comme JavaScript les écrit (`String(8.0)` : « 8 »).
    NumberTexts {
        values: Vec<f64>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum TextAnswer {
    MediaClocks(Vec<String>),
    MediaClocksMs(Vec<String>),
    WhenTexts(Vec<String>),
    DayTexts(Vec<Option<String>>),
    DurationTexts(Vec<Option<String>>),
    SizeTexts(Vec<String>),
    RateTexts(Vec<Option<String>>),
    MonthNames(MonthNames),
    CivilTimes(Vec<CivilTime>),
    CivilDays(Vec<Option<CivilDay>>),
    DayNumbers(Vec<Option<i64>>),
    ParsedDates(Vec<Option<i64>>),
    NumberTexts(Vec<String>),
}

/// Les bornes d'une date de JavaScript : au-delà, le calendrier déborderait.
const MAX_DATE_MS: f64 = 8.64e15;
const MAX_DAYS: i64 = 100_000_000;
const MAX_YEAR: i64 = 275_760;

/// Un instant ramené dans les bornes d'une date (`NaN` et l'infini restent à la règle).
fn bounded(at_ms: f64) -> f64 {
    if at_ms.is_finite() {
        at_ms.clamp(-MAX_DATE_MS, MAX_DATE_MS)
    } else {
        at_ms
    }
}

pub fn handle(intent: TextIntent) -> TextAnswer {
    use TextAnswer as A;
    use TextIntent as I;
    match intent {
        I::MediaClocks { seconds } => A::MediaClocks(seconds.into_iter().map(media_clock).collect()),
        I::MediaClocksMs { ms } => A::MediaClocksMs(ms.into_iter().map(media_clock_ms).collect()),
        I::WhenTexts { lang, items } => A::WhenTexts(
            items
                .iter()
                .map(|ask| format_when(bounded(ask.instant.at_ms), ask.instant.offset_minutes, &lang, ask.style))
                .collect(),
        ),
        I::DayTexts { lang, items } => A::DayTexts(
            items
                .iter()
                .map(|ask| format_day_text(&ask.day, &lang, ask.style))
                .collect(),
        ),
        I::DurationTexts { lang, items } => A::DurationTexts(
            (items.iter())
                .map(|ask| duration_text(ask.ms, &lang, ask.style))
                .collect(),
        ),
        I::SizeTexts { lang, bytes } => {
            A::SizeTexts(bytes.into_iter().map(|bytes| size_or_unknown(bytes, &lang)).collect())
        }
        I::RateTexts { lang, bytes_per_second } => A::RateTexts(
            (bytes_per_second.into_iter())
                .map(|rate| rate_text(rate, &lang))
                .collect(),
        ),
        I::MonthNames { lang } => {
            let french = is_french(&lang);
            let names = |name: fn(u32, bool) -> &'static str| (1..=12).map(move |month| name(month, french).to_owned());
            A::MonthNames(MonthNames {
                short: names(month_short).collect(),
                long: names(month_long).collect(),
            })
        }
        I::CivilTimes { items } => A::CivilTimes(
            items
                .iter()
                .map(|ask| civil_time(bounded(ask.at_ms), ask.offset_minutes))
                .collect(),
        ),
        I::CivilDays { days } => A::CivilDays(
            days.into_iter()
                .map(|days| {
                    (-MAX_DAYS..=MAX_DAYS).contains(&days).then(|| {
                        let (year, month, day) = civil_from_days(days);
                        CivilDay { year, month, day }
                    })
                })
                .collect(),
        ),
        I::DayNumbers { dates } => A::DayNumbers(
            dates
                .into_iter()
                .map(|date| {
                    let known = (-MAX_YEAR..=MAX_YEAR).contains(&date.year);
                    known.then(|| days_from_civil(date.year, date.month, date.day))
                })
                .collect(),
        ),
        I::ParsedDates { values } => A::ParsedDates(values.iter().map(|value| js_date_parse(value)).collect()),
        I::NumberTexts { values } => A::NumberTexts(values.into_iter().map(js_number_string).collect()),
    }
}

#[cfg(test)]
#[path = "door_tests.rs"]
mod tests;

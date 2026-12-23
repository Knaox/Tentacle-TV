//! Les MOTS des chiffres : une durée, un jour, une part — les règles du moteur, dans la langue de l'app.
use tentacle_client::{StatsLocale, stats_percent, stats_watch_time};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::{t, when};

fn locale() -> StatsLocale {
    if i18n::current_lang() == Lang::Fr {
        StatsLocale::Fr
    } else {
        StatsLocale::En
    }
}

/// « 3 h 20 », « 45 min » ; au-delà d'une journée, des heures rondes (« 67 h ») : la page entière compte en
/// heures, et des jours ne s'y comparent pas.
pub fn duration(seconds: f64) -> String {
    if seconds >= 86_400.0 {
        return format!("{} h", (seconds / 3600.0).round());
    }
    stats_watch_time(seconds, locale())
}

pub fn percent(share: f64) -> String {
    stats_percent(share, locale())
}

/// « AAAA-MM-JJ » → « 12 nov. 2026 » ou « 12 nov. » ; « AAAA-MM » → « novembre 2026 ».
pub fn day(key: &str, with_year: bool) -> String {
    let mut parts = key.split('-').map(|part| part.parse::<i64>().unwrap_or(0));
    let mut next = |fallback| parts.next().unwrap_or(fallback);
    let (year, month, date) = (next(0), (next(1) - 1).max(0), next(0));
    if date == 0 {
        let month = t!(&format!("stats:month_{month}"));
        return t!("stats:dateMonth", month = month, year = year);
    }
    let month = month_short(month);
    if with_year {
        t!("stats:dateDayYear", day = date, month = month, year = year)
    } else {
        t!("stats:dateDay", day = date, month = month)
    }
}

/// Le mois court de rang `index` (janvier : 0).
pub fn month_short(index: i64) -> String {
    t!(&format!("stats:monthShort_{index}"))
}

/// Un jour ISO en mots courts ; rien si ce n'est pas une date.
pub fn short_day(iso: &str) -> String {
    when::try_when_day(iso, when::WhenStyle::Day).unwrap_or_default()
}

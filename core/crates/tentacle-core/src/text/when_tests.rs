//! Les dates de l'app : la parité avec `Intl.DateTimeFormat` de Node (`core/parity/text/when.cases.json`,
//! `apps/web/src/lib/when.parity.test.ts`), puis ce que les cas ne disent pas.

use serde::Deserialize;

use super::{WhenStyle, format_day_text, format_when, is_french, month_long, month_short};
use crate::parity;

#[derive(Deserialize)]
struct Input {
    at: f64,
    offset: i32,
    lang: String,
    style: WhenStyle,
}

#[test]
fn dates_read_like_intl() {
    let cases = parity::load::<Input, String>("text/when.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let Input {
            at,
            offset,
            lang,
            style,
        } = case.input;
        assert_eq!(format_when(at, offset, &lang, style), case.expected, "{}", case.name);
    }
}

#[test]
fn the_language_is_read_from_its_head_and_months_are_bounded() {
    assert!(is_french("fr") && is_french("fr-FR") && is_french("FR"));
    assert!(!is_french("en") && !is_french("") && !is_french("f"));
    assert_eq!(month_short(9, true), "sept.");
    assert_eq!(month_long(13, false), "December", "un mois hors bornes ne panique pas");
    assert_eq!(month_short(0, false), "Jan");
}

#[derive(Deserialize)]
struct DayInput {
    ymd: String,
    lang: String,
    style: WhenStyle,
}

#[test]
fn days_read_like_intl() {
    let cases = parity::load::<DayInput, String>("text/whenDay.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let DayInput { ymd, lang, style } = case.input;
        assert_eq!(
            format_day_text(&ymd, &lang, style).as_deref(),
            Some(case.expected.as_str()),
            "{}",
            case.name
        );
    }
}

#[test]
fn a_text_that_is_not_a_day_is_refused() {
    for text in ["", "2026", "2026-02-30", "2026-13-01", "2026-1-05", "20261105", "hier"] {
        assert_eq!(format_day_text(text, "fr", WhenStyle::Day), None, "{text}");
    }
    // Une date ISO complète se lit par son jour.
    assert_eq!(
        format_day_text("2026-11-20T23:59:00Z", "fr", WhenStyle::WeekdayDay).as_deref(),
        Some("ven. 20 nov.")
    );
}

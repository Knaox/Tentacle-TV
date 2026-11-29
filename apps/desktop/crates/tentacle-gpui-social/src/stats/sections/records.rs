//! « Vos records » (`RecordsGrid.tsx`) : la journée la plus remplie, la plus longue suite de jours,
//! le marathon (le plus de temps sur une série en un jour), la plus longue séance. Un record absent
//! (trop peu de données) n'a pas de place ; aucun, pas de section. Les mises en forme sont celles de
//! `createStatsFormatter` (durée « 3 h 20 », jour « 12 nov. 2026 »), sans `Intl`.
//! Écart : les icônes de la référence (trophée, calendrier coché, flamme, pop-corn) ne sont pas au
//! kit — des signes voisins à la place (demandés à `ecrans`).
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// `formatWatchTime` : « 2 j 4 h », « 3 h 20 » (« 3 h 20 min »), « 45 min ».
pub(super) fn duration(seconds: f64) -> String {
    let french = i18n::current_lang() == Lang::Fr;
    if seconds <= 0.0 {
        return "0 min".to_owned();
    }
    if seconds < 60.0 {
        return "< 1 min".to_owned();
    }
    let minutes = (seconds / 60.0).floor() as i64;
    let (days, hours, rest) = (minutes / 60 / 24, (minutes / 60) % 24, minutes % 60);
    let day_unit = if french { "j" } else { "d" };
    match (days, hours, rest) {
        (d, 0, _) if d > 0 => format!("{d} {day_unit}"),
        (d, h, _) if d > 0 => format!("{d} {day_unit} {h} h"),
        (_, h, 0) if h > 0 => format!("{h} h"),
        (_, h, m) if h > 0 && french => format!("{h} h {m:02}"),
        (_, h, m) if h > 0 => format!("{h} h {m} min"),
        (_, _, m) => format!("{m} min"),
    }
}

/// `day(key, withYear)` : « AAAA-MM-JJ » → `dateDay` / `dateDayYear` ; « AAAA-MM » → `dateMonth`.
pub(super) fn day(key: &str, with_year: bool) -> String {
    let mut parts = key.split('-').map(|part| part.parse::<i64>().unwrap_or(0));
    let (year, month, date) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(1),
        parts.next().unwrap_or(0),
    );
    let month = (month - 1).max(0);
    if date == 0 {
        return t!(
            "stats:dateMonth",
            month = t!(&format!("stats:month_{month}")),
            year = year
        );
    }
    let short = t!(&format!("stats:monthShort_{month}"));
    if with_year {
        t!("stats:dateDayYear", day = date, month = short, year = year)
    } else {
        t!("stats:dateDay", day = date, month = short)
    }
}

fn card(glyph: Icon, label: String, value: String, detail: String) -> Div {
    let p = theme::palette();
    div()
        .min_w(px(200.0))
        .flex_1()
        .flex()
        .items_start()
        .gap(px(12.0))
        .child(
            div()
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_XL)
                .bg(p.fill_soft)
                .child(icon(glyph, px(18.0), p.accent)),
        )
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(label),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(20.0))
                        .line_height(px(25.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child(value),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(17.0))
                        .text_color(p.text_secondary)
                        .child(detail),
                ),
        )
}

/// Les cartes des records de la période ; `None` : aucun record, pas de section.
pub fn records(raw: &Value) -> Option<Div> {
    let records = &raw["records"];
    let number = |value: &Value| value.as_f64().unwrap_or(0.0);
    let text = |value: &Value| value.as_str().unwrap_or("").to_owned();
    let mut cards = Vec::new();
    let biggest = &records["biggestDay"];
    if number(&biggest["seconds"]) >= 60.0 {
        cards.push(card(
            Icon::StarFill,
            t!("stats:record_biggestDay"),
            duration(number(&biggest["seconds"])),
            day(&text(&biggest["date"]), true),
        ));
    }
    let streak = &records["longestStreak"];
    if number(&streak["days"]) >= 2.0 {
        let (from, to) = (text(&streak["from"]), text(&streak["to"]));
        cards.push(card(
            Icon::CalendarBlank,
            t!("stats:record_longestStreak"),
            t!("stats:recordDetail_longestStreak", count = number(&streak["days"])),
            if from == to {
                day(&to, true)
            } else {
                format!("{} → {}", day(&from, false), day(&to, true))
            },
        ));
    }
    let binge = &records["binge"];
    if number(&binge["seconds"]) > 0.0 {
        cards.push(card(
            Icon::Lightning,
            t!("stats:record_binge"),
            duration(number(&binge["seconds"])),
            t!(
                "stats:recordBingeDetail",
                series = text(&binge["seriesName"]),
                episodes = number(&binge["episodes"]),
                date = day(&text(&binge["date"]), true)
            ),
        ));
    }
    let session = &records["longestSession"];
    if number(&session["seconds"]) >= 60.0 {
        cards.push(card(
            Icon::FilmSlate,
            t!("stats:record_longestSession"),
            duration(number(&session["seconds"])),
            t!(
                "stats:recordSessionDetail",
                title = text(&session["title"]),
                date = day(&text(&session["date"]), true)
            ),
        ));
    }
    if cards.is_empty() {
        return None;
    }
    Some(div().flex().flex_wrap().gap_x(px(24.0)).gap_y(px(20.0)).children(cards))
}

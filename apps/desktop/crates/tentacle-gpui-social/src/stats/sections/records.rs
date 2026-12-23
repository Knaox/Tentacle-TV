//! « Vos records » : la journée la plus remplie, la plus longue suite de jours, le marathon, la plus longue
//! séance. Un record absent (trop peu de données) n'a pas de place ; aucun : pas de section.
use gpui::{AnyElement, IntoElement, ParentElement, Pixels, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{t, theme};

use super::super::look::{pan, pan_room, rows};
use super::super::words::{day, duration};

fn record(label: String, value: String, detail: String, wide: Pixels) -> AnyElement {
    let p = theme::palette();
    pan()
        .child(
            div()
                .mb(px(6.0))
                .text_size(px(13.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(label),
        )
        .child(title(value, TitleSize::D2).max_width(wide))
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(detail),
        )
        .into_any_element()
}

/// Les records de la période ; `None` : aucun.
pub fn records(raw: &Value, per_row: u16, room: Pixels) -> Option<impl IntoElement> {
    let wide = pan_room(room, per_row);
    let records = &raw["records"];
    let number = |value: &Value| value.as_f64().unwrap_or(0.0);
    let text = |value: &Value| value.as_str().unwrap_or("").to_owned();
    let mut found = Vec::new();
    let biggest = &records["biggestDay"];
    if number(&biggest["seconds"]) >= 60.0 {
        found.push(record(
            t!("stats:record_biggestDay"),
            duration(number(&biggest["seconds"])),
            day(&text(&biggest["date"]), true),
            wide,
        ));
    }
    let streak = &records["longestStreak"];
    if number(&streak["days"]) >= 2.0 {
        let (from, to) = (text(&streak["from"]), text(&streak["to"]));
        found.push(record(
            t!("stats:record_longestStreak"),
            t!("stats:recordDetail_longestStreak", count = number(&streak["days"])),
            format!("{} → {}", day(&from, false), day(&to, true)),
            wide,
        ));
    }
    let binge = &records["binge"];
    if number(&binge["seconds"]) > 0.0 {
        found.push(record(
            t!("stats:record_binge"),
            duration(number(&binge["seconds"])),
            t!(
                "stats:recordBingeDetail",
                series = text(&binge["seriesName"]),
                episodes = number(&binge["episodes"]),
                date = day(&text(&binge["date"]), true)
            ),
            wide,
        ));
    }
    let session = &records["longestSession"];
    if number(&session["seconds"]) >= 60.0 {
        found.push(record(
            t!("stats:record_longestSession"),
            duration(number(&session["seconds"])),
            t!(
                "stats:recordSessionDetail",
                title = text(&session["title"]),
                date = day(&text(&session["date"]), true)
            ),
            wide,
        ));
    }
    (!found.is_empty()).then(|| rows(found, per_row))
}

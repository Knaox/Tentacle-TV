//! « À propos de ces chiffres » (`StatsAbout.tsx`) : d'où vient chaque nombre, dit simplement — la
//! mesure et sa date de départ, l'estimation d'avant, les comptes Jellyfin, le fuseau appliqué, les
//! origines, l'écoute, les records, la date du profil de goût. Replié par défaut.
use gpui::{AnyElement, ClickEvent, FontWeight, ParentElement, Styled, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::super::sections::short_day;

/// Les lignes, dans l'ordre de la référence.
fn lines(raw: &Value) -> Vec<String> {
    let since = raw["measuredSince"]
        .as_str()
        .map(short_day)
        .filter(|day| !day.is_empty());
    let mut out = Vec::new();
    if let Some(day) = &since {
        out.push(t!("stats:aboutMeasured", date = day.clone()));
        out.push(t!("stats:aboutEstimated"));
    } else {
        out.push(t!("stats:aboutNoMeasure"));
    }
    out.push(t!("stats:aboutCounts"));
    out.push(t!(
        "stats:aboutTimeZone",
        timeZone = raw["timeZone"].as_str().unwrap_or("UTC").to_owned()
    ));
    out.push(t!("stats:aboutOrigins"));
    if let Some(day) = raw["listening"]["since"]
        .as_str()
        .map(short_day)
        .filter(|day| !day.is_empty())
    {
        out.push(t!("stats:aboutListening", date = day));
    }
    out.push(t!("stats:aboutRecords"));
    if let Some(day) = raw["taste"]["computedAt"]
        .as_str()
        .map(short_day)
        .filter(|day| !day.is_empty())
    {
        out.push(t!("stats:aboutTaste", date = day));
    }
    out
}

/// Le repli ; `on_toggle` l'ouvre ou le ferme.
pub fn about(
    raw: &Value,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let p = theme::palette();
    div()
        .rounded(theme::RADIUS_2XL)
        .bg(p.fill_faint)
        .border_1()
        .border_color(p.border_subtle)
        .child(
            div()
                .id("stats-about")
                .px(px(16.0))
                .py(px(12.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .hover(|style| style.text_color(p.text_primary))
                .child(icon(Icon::Info, px(16.0), p.text_secondary))
                .child(div().flex_1().child(t!("stats:aboutTitle")))
                .child(icon(
                    if open { Icon::CaretUp } else { Icon::CaretDown },
                    px(16.0),
                    p.text_secondary,
                ))
                .on_click(on_toggle),
        )
        .when(open, |section| {
            section.child(
                div()
                    .px(px(16.0))
                    .pb(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .text_size(px(13.0))
                    .line_height(px(21.0))
                    .text_color(p.text_tertiary)
                    .children(lines(raw).into_iter().map(|line| div().child(line))),
            )
        })
        .into_any_element()
}

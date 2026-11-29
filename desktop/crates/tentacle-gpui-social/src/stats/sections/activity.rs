//! La frise d'ACTIVITÉ (`ActivityChart.tsx`) : des colonnes (heures par jour, mois ou année), le
//! mesuré à la base, l'estimé (même teinte à 55 %) posé dessus, séparés de 2 ; une seule échelle,
//! graduations rondes (`nice_axis` du moteur), grille en traits fins ; la plus haute porte sa
//! valeur ; la légende quand les deux sortes sont là ; le temps sans date dessous.
//! Écarts : ni le survol ni le clavier (infobulle d'une colonne), ni l'arrondi au bout des colonnes.
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::*, px, relative};
use serde_json::Value;
use tentacle_client::nice_axis;
use tentacle_gpui_kit::{t, theme};

use super::records::duration;

const PLOT_H: f32 = 180.0;
const TOP: f32 = 22.0;
const LEFT: f32 = 40.0;

/// `f.tick(unit, key)` : le jour, le mois court, l'année.
fn tick(unit: &str, key: &str) -> String {
    let mut parts = key.split('-');
    let (year, month, day) = (parts.next(), parts.next(), parts.next());
    match unit {
        "day" => day.map(|d| d.trim_start_matches('0').to_owned()).unwrap_or_default(),
        "month" => {
            let index = month.and_then(|m| m.parse::<i64>().ok()).map_or(0, |m| (m - 1).max(0));
            t!(&format!("stats:monthShort_{index}"))
        }
        _ => year.unwrap_or_default().to_owned(),
    }
}

/// La frise ; `None` : pas de frise lue.
pub fn activity(raw: &Value) -> Option<Div> {
    let timeline = &raw["timeline"];
    let unit = timeline["unit"].as_str().unwrap_or("day").to_owned();
    let buckets = timeline["buckets"].as_array()?;
    if buckets.is_empty() {
        return None;
    }
    let p = theme::palette();
    let seconds = |bucket: &Value, key: &str| bucket[key].as_f64().unwrap_or(0.0);
    let totals: Vec<f64> = buckets
        .iter()
        .map(|b| seconds(b, "measuredSeconds") + seconds(b, "estimatedSeconds"))
        .collect();
    let max_seconds = totals.iter().copied().fold(0.0_f64, f64::max);
    let axis = nice_axis(max_seconds / 3600.0, 4.0);
    let peak = (max_seconds > 0.0)
        .then(|| totals.iter().position(|v| *v == max_seconds))
        .flatten();
    let has_measured = buckets.iter().any(|b| seconds(b, "measuredSeconds") > 0.0);
    let has_estimated = buckets.iter().any(|b| seconds(b, "estimatedSeconds") > 0.0);
    let height_of = |secs: f64| px(((secs / 3600.0 / axis.max) as f32 * PLOT_H).max(0.0));
    let estimated_color = gpui::Rgba { a: 0.55, ..p.accent };
    let n = buckets.len();
    let label_every = (n / 12).max(1);

    let mut plot = div()
        .absolute()
        .left(px(LEFT))
        .right(px(6.0))
        .top(px(TOP))
        .h(px(PLOT_H))
        .flex()
        .items_end();
    let mut labels = div()
        .absolute()
        .left(px(LEFT))
        .right(px(6.0))
        .top(px(TOP + PLOT_H + 6.0))
        .flex();
    for (index, bucket) in buckets.iter().enumerate() {
        let (measured, estimated) = (seconds(bucket, "measuredSeconds"), seconds(bucket, "estimatedSeconds"));
        let both = measured > 0.0 && estimated > 0.0;
        let column = div()
            .w(relative(0.62))
            .max_w(px(24.0))
            .flex()
            .flex_col()
            .when_some_label(peak == Some(index), duration(totals[index]))
            .when(estimated > 0.0, |c| {
                c.child(div().w_full().h(height_of(estimated)).bg(estimated_color))
            })
            .when(both, |c| c.child(div().h(px(2.0))))
            .when(measured > 0.0, |c| {
                c.child(div().w_full().h(height_of(measured)).bg(p.accent))
            });
        plot = plot.child(
            div()
                .flex_1()
                .h_full()
                .flex()
                .items_end()
                .justify_center()
                .child(column),
        );
        let shown = index == n - 1 || (n - 1 - index) % label_every == 0;
        labels = labels.child(
            div()
                .flex_1()
                .flex()
                .justify_center()
                .text_size(px(11.0))
                .text_color(p.text_tertiary)
                .child(if shown {
                    tick(&unit, bucket["key"].as_str().unwrap_or(""))
                } else {
                    String::new()
                }),
        );
    }
    let mut grid = div().absolute().inset_0();
    for value in &axis.ticks {
        let y = TOP + PLOT_H - (*value / axis.max) as f32 * PLOT_H;
        let text = if value.fract() == 0.0 {
            format!("{} h", *value as i64)
        } else {
            format!("{value:.1} h")
        };
        grid = grid
            .child(
                div()
                    .absolute()
                    .left(px(LEFT))
                    .right(px(6.0))
                    .top(px(y))
                    .h(px(1.0))
                    .bg(p.border_subtle),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .w(px(LEFT - 8.0))
                    .top(px(y - 8.0))
                    .flex()
                    .justify_end()
                    .text_size(px(11.0))
                    .text_color(p.text_tertiary)
                    .child(text),
            );
    }
    let legend = (has_measured && has_estimated).then(|| {
        let swatch = |color: gpui::Rgba, label: String| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().size(px(10.0)).rounded(px(2.0)).bg(color))
                .child(label)
        };
        div()
            .flex()
            .gap(px(16.0))
            .text_size(px(12.0))
            .text_color(p.text_secondary)
            .child(swatch(p.accent, t!("stats:legendMeasured")))
            .child(swatch(estimated_color, t!("stats:legendEstimated")))
    });
    let undated = timeline["undatedSeconds"].as_f64().unwrap_or(0.0);
    Some(
        div()
            .children(legend)
            .child(
                div()
                    .relative()
                    .mt(px(12.0))
                    .h(px(TOP + PLOT_H + 26.0))
                    .child(grid)
                    .child(plot)
                    .child(labels),
            )
            .children((undated > 0.0).then(|| {
                div()
                    .mt(px(12.0))
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("stats:activityUndated", duration = duration(undated)))
            })),
    )
}

/// La valeur de la colonne la plus haute, posée au-dessus d'elle.
trait PeakLabel {
    fn when_some_label(self, on: bool, text: String) -> Self;
}

impl PeakLabel for Div {
    fn when_some_label(self, on: bool, text: String) -> Self {
        if !on {
            return self;
        }
        let p = theme::palette();
        self.relative().child(
            div()
                .absolute()
                .top(px(-18.0))
                .left(px(-30.0))
                .right(px(-30.0))
                .flex()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(text),
        )
    }
}

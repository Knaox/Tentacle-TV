//! LE TOTAL GÉANT : la phrase, le chiffre et son unité à la taille d'une affiche, la période et le partage,
//! puis d'où vient le chiffre.
use gpui::{AnyElement, Div, ParentElement, Pixels, Styled, Window, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{TitleSize, rolling};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, icon, t};

use super::words::short_day;

/// La largeur moyenne d'un signe de la condensée, en parts de sa taille : de quoi tenir sur une ligne.
const SIGN: f32 = 0.45;

/// La taille du total (`clamp(90px, 15vw, 240px)`), rapetissée s'il ne tient pas dans `room`. PUR.
fn total_size(window: f32, room: f32, signs: usize) -> f32 {
    let wanted = (window * 0.15).clamp(90.0, 240.0);
    wanted.min(room / (signs.max(1) as f32 * SIGN)).max(56.0)
}

pub fn hero(
    stats: &StatsPage,
    raw: &Value,
    period: &str,
    pending: bool,
    tools: Vec<AnyElement>,
    room: Pixels,
    window: &Window,
) -> Div {
    let p = theme::palette();
    let unit = if stats.hero.unit == "hours" {
        "stats:unitHours"
    } else {
        "stats:unitMinutes"
    };
    let total = format!("{} {}", stats.hero.value, t!(unit, count = stats.hero.count));
    let size = total_size(
        f32::from(window.viewport_size().width),
        f32::from(room),
        total.chars().count(),
    );
    let scale = TextScale {
        size: px(size),
        line_height: px((size * 0.86).round()),
        ..theme::title(TitleSize::D0, window)
    };
    div()
        .child(
            div()
                .when(pending, |block| block.opacity(0.55))
                .child(
                    div()
                        .text_size(px(18.0))
                        .line_height(px(27.0))
                        .text_color(p.text_secondary)
                        .child(t!(&format!("stats:heroLead_{period}"))),
                )
                .child(
                    div()
                        .text_color(p.text_primary)
                        .child(rolling("stats.total", total, scale)),
                ),
        )
        .child(
            div()
                .mt(px(16.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .children(tools),
        )
        .child(
            div()
                .mt(px(14.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(icon(Icon::Info, px(14.0), p.text_tertiary))
                .child(source(raw)),
        )
        .when(little_history(raw), |hero| {
            hero.child(
                div()
                    .mt(px(6.0))
                    .text_size(px(15.0))
                    .text_color(p.text_secondary)
                    .child(t!("stats:littleHistory")),
            )
        })
}

/// Mesuré, estimé ou les deux, et depuis quand.
fn source(raw: &Value) -> String {
    let seconds = |key: &str| raw["totals"][key].as_f64().unwrap_or(0.0);
    let since = raw["measuredSince"].as_str().map(short_day).unwrap_or_default();
    match (seconds("measuredSeconds") > 0.0, seconds("estimatedSeconds") > 0.0) {
        (true, true) => t!("stats:sourceMixed", date = since),
        (true, false) => t!("stats:sourceMeasured", date = since),
        _ => t!("stats:sourceEstimated"),
    }
}

/// Moins de deux heures vues : le profil n'est pas encore net.
fn little_history(raw: &Value) -> bool {
    let seconds = raw["totals"]["seconds"].as_f64().unwrap_or(0.0);
    seconds > 0.0 && seconds < 7200.0
}

/// Les quatre comptes de la période, en grand, sans boîte.
pub fn counters(stats: &StatsPage, window: &Window) -> Div {
    let p = theme::palette();
    let counts = [
        (&stats.movies, t!("stats:kpiMovies", count = stats.counts.movies)),
        (&stats.episodes, t!("stats:kpiEpisodes", count = stats.counts.episodes)),
        (&stats.series, t!("stats:kpiSeries", count = stats.counts.series)),
        (
            &stats.active_days,
            t!("stats:kpiDays", count = stats.counts.active_days),
        ),
    ];
    div()
        .mt(px(40.0))
        .flex()
        .flex_wrap()
        .gap_x(px(56.0))
        .gap_y(px(20.0))
        .children(counts.into_iter().enumerate().map(|(at, (value, label))| {
            let scale = theme::title(TitleSize::D2, window);
            let value = rolling(("stats.count", at), value.clone(), scale);
            div().child(div().text_color(p.text_primary).child(value)).child(
                div()
                    .mt(px(4.0))
                    .text_size(px(15.0))
                    .text_color(p.text_secondary)
                    .child(label),
            )
        }))
}

#[cfg(test)]
mod tests {
    use super::total_size;

    #[test]
    fn the_total_follows_the_window_and_never_leaves_its_line() {
        assert_eq!(total_size(1440.0, 1130.0, "328 heures".len()).round(), 216.0);
        assert_eq!(total_size(960.0, 780.0, "328 heures".len()).round(), 144.0);
        let long = total_size(1440.0, 1130.0, "12 345 heures".len());
        assert!(long < 200.0 && long * 13.0 * 0.45 <= 1130.5);
    }
}

//! LA CARTE DES HEURES (`.heat`) : le jour et l'heure dominants en titre, la grille jour × heure du temps
//! MESURÉ en cinq pas d'une seule couleur, l'infobulle de chaque case. La lecture et les pas sont au moteur.
use gpui::{Div, ParentElement, Rgba, Styled, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{analyze_rhythm, heat_level};
use tentacle_gpui_kit::components::{TitleSize, tip, title};
use tentacle_gpui_kit::{t, theme};

use super::super::look::small;
use super::super::words::duration;

const HOURS: usize = 24;
/// La couleur vive, de la veilleuse au plein.
const LEVELS: [f32; 5] = [0.06, 0.28, 0.5, 0.75, 1.0];
const DAY_WIDTH: f32 = 44.0;

fn heat(level: usize) -> Rgba {
    Rgba {
        a: LEVELS[level.min(4)],
        ..theme::palette().accent
    }
}

/// La grille ; `None` : pas de rythme lu (serveur d'avant).
pub fn rhythm(raw: &Value) -> Option<Div> {
    let grid: Vec<f64> = raw["rhythm"]["grid"]
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .collect();
    if grid.len() < 7 * HOURS {
        return None;
    }
    let p = theme::palette();
    let insight = analyze_rhythm(&grid);
    if insight.total_seconds <= 0.0 {
        return Some(
            div()
                .child(title(t!("stats:rhythmTitle"), TitleSize::D3))
                .child(small(t!("stats:rhythmEmpty")).mt(px(8.0)).max_w(px(460.0))),
        );
    }
    let max = grid.iter().copied().fold(0.0_f64, f64::max);
    let headline = match (insight.top_weekday, insight.top_hour) {
        (Some(day), Some(hour)) => t!(
            "stats:rhythmInsight",
            weekday = t!(&format!("stats:weekday_{day}")),
            hour = hour
        ),
        _ => t!("stats:rhythmTitle"),
    };
    let daypart = insight
        .top_daypart
        .map(|part| t!("stats:rhythmDaypart", daypart = t!(&format!("stats:daypart_{part}"))));
    let mut rows = div().mt(px(16.0)).flex().flex_col().gap(px(3.0));
    for day in 0..7 {
        let mut row = div().flex().items_center().gap(px(3.0)).child(
            div()
                .w(px(DAY_WIDTH))
                .flex_none()
                .text_size(px(12.5))
                .text_color(p.text_tertiary)
                .child(t!(&format!("stats:weekdayShort_{day}"))),
        );
        for hour in 0..HOURS {
            let seconds = grid[day * HOURS + hour];
            let slot = t!(
                "stats:rhythmSlot",
                weekday = t!(&format!("stats:weekday_{day}")),
                from = hour,
                to = (hour + 1) % HOURS
            );
            let time = if seconds > 0.0 {
                duration(seconds)
            } else {
                t!("stats:noViewing")
            };
            row = row.child(
                div()
                    .id(("stats-heat", day * HOURS + hour))
                    .flex_1()
                    .h(px(23.0))
                    .rounded(px(4.0))
                    .bg(heat(heat_level(seconds, max) as usize))
                    .tooltip(tip(format!("{slot} : {time}"))),
            );
        }
        rows = rows.child(row);
    }
    let mut axis = div().flex().gap(px(3.0)).child(div().w(px(DAY_WIDTH)).flex_none());
    for hour in 0..HOURS {
        let mark = (hour % 6 == 0).then(|| div().absolute().whitespace_nowrap().child(format!("{hour} h")));
        axis = axis.child(div().relative().h(px(18.0)).flex_1().children(mark));
    }
    let legend = div()
        .flex()
        .items_center()
        .gap(px(5.0))
        .child(div().mr(px(3.0)).child(t!("stats:rhythmLess")))
        .children((0..5).map(|level| div().size(px(12.0)).rounded(px(3.0)).bg(heat(level))))
        .child(div().ml(px(3.0)).child(t!("stats:rhythmMore")));
    Some(
        div()
            .child(title(headline, TitleSize::D3))
            .children(daypart.map(|line| {
                div()
                    .mt(px(6.0))
                    .text_size(px(15.0))
                    .text_color(p.text_tertiary)
                    .child(line)
            }))
            .child(rows.child(axis.text_size(px(12.5)).text_color(p.text_tertiary)))
            .child(
                div()
                    .mt(px(10.0))
                    .flex()
                    .flex_wrap()
                    .justify_between()
                    .gap_x(px(18.0))
                    .gap_y(px(4.0))
                    .text_size(px(12.5))
                    .line_height(px(18.0))
                    .text_color(p.text_tertiary)
                    .child(legend)
                    .child(t!("stats:rhythmNote")),
            ),
    )
}

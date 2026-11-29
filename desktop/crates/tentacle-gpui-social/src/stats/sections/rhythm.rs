//! « Quand regardez-vous ? » (`RhythmHeatmap.tsx`) : la grille jour × heure du temps MESURÉ, en quatre
//! niveaux d'une seule teinte (la marque) séparés par 2 de fond, la phrase qui dit l'essentiel (le
//! jour et l'heure dominants, le moment de la journée), l'échelle « Moins … Plus » et la note. La
//! lecture de la grille et les niveaux sont au MOTEUR (`analyze_rhythm`, `heat_level`).
//! Écarts : ni l'infobulle d'une case, ni le tableau replié (`RhythmTable`).
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::{analyze_rhythm, heat_level};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme;

const HOURS: usize = 24;
/// `LEVEL_ALPHA` : la marque, du plus discret au plein.
const LEVEL_ALPHA: [f32; 5] = [0.0, 0.24, 0.46, 0.7, 1.0];

fn heat(level: usize) -> gpui::Rgba {
    let p = theme::palette();
    if level == 0 {
        return p.fill_soft;
    }
    gpui::Rgba {
        a: LEVEL_ALPHA[level.min(4)],
        ..p.accent
    }
}

fn cell(level: usize) -> Div {
    div().flex_1().h(px(18.0)).rounded(px(3.0)).bg(heat(level))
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
                .rounded(theme::RADIUS_XL)
                .bg(p.fill_faint)
                .px(px(16.0))
                .py(px(24.0))
                .flex()
                .justify_center()
                .text_size(px(14.0))
                .text_color(p.text_tertiary)
                .child(t!("stats:rhythmEmpty")),
        );
    }
    let max = grid.iter().copied().fold(0.0_f64, f64::max);
    let headline = match (insight.top_weekday, insight.top_hour) {
        (Some(day), Some(hour)) => t!(
            "stats:rhythmInsight",
            weekday = t!(&format!("stats:weekday_{day}")),
            hour = hour
        ),
        _ => String::new(),
    };
    let daypart = insight
        .top_daypart
        .map(|part| t!("stats:rhythmDaypart", daypart = t!(&format!("stats:daypart_{part}"))));
    let mut rows = div().mt(px(16.0)).flex().flex_col().gap(px(2.0));
    for day in 0..7 {
        let mut row = div().flex().items_center().gap(px(2.0)).child(
            div()
                .w(px(40.0))
                .flex_none()
                .pr(px(4.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_tertiary)
                .child(t!(&format!("stats:weekdayShort_{day}"))),
        );
        for hour in 0..HOURS {
            row = row.child(cell(heat_level(grid[day * HOURS + hour], max) as usize));
        }
        rows = rows.child(row);
    }
    let mut axis = div().flex().gap(px(2.0)).child(div().w(px(40.0)).flex_none());
    for hour in 0..HOURS {
        axis = axis.child(
            div()
                .flex_1()
                .flex()
                .justify_center()
                .text_size(px(10.0))
                .text_color(p.text_tertiary)
                .child(if hour % 3 == 0 { hour.to_string() } else { String::new() }),
        );
    }
    let legend = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(11.0))
        .text_color(p.text_tertiary)
        .child(t!("stats:rhythmLess"))
        .children((0..5).map(|level| div().size(px(12.0)).rounded(px(3.0)).bg(heat(level))))
        .child(t!("stats:rhythmMore"));
    Some(
        div()
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(headline),
            )
            .children(daypart.map(|line| {
                div()
                    .mt(px(2.0))
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(line)
            }))
            .child(rows.child(axis))
            .child(
                div()
                    .mt(px(12.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(legend)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(p.text_tertiary)
                            .child(t!("stats:rhythmNote")),
                    ),
            ),
    )
}

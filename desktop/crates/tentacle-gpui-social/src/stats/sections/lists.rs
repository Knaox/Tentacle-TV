//! Les listes de `/stats` : les genres en barres, les séries et les films.
use super::*;

/// Les genres : le nom, la part en barre (dégradé de la jauge), le pourcentage et la durée.
pub(super) fn genres(rows: &[StatsShareRow]) -> Div {
    let p = theme::palette();
    rows.iter().fold(div().flex().flex_col().gap(px(12.0)), |list, row| {
        list.child(
            div()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(14.0))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_primary)
                                .child(row.label.clone()),
                        )
                        .child(
                            div()
                                .text_color(p.text_tertiary)
                                .child(format!("{} · {}", row.percent, row.time)),
                        ),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .h(px(6.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.gauge_track)
                        .child(
                            div()
                                .h_full()
                                .w(relative(row.share as f32))
                                .rounded(theme::RADIUS_PILL)
                                .bg(theme::gauge_gradient()),
                        ),
                ),
        )
    })
}

/// Une liste de titres : le nom (l'année), les épisodes d'une série, la durée.
pub(super) fn titles(rows: &[StatsTitleRow], series: bool) -> Div {
    let p = theme::palette();
    rows.iter()
        .enumerate()
        .fold(div().flex().flex_col(), |list, (index, row)| {
            let name = match row.year {
                Some(year) => format!("{} ({year})", row.name),
                None => row.name.clone(),
            };
            let detail = if series {
                format!("{} · {}", t!("stats:seriesEpisodes", count = row.episodes), row.time)
            } else {
                row.time.clone()
            };
            let line = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .py(px(10.0))
                .text_size(px(14.0))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child(name),
                )
                .child(div().flex_none().text_color(p.text_tertiary).child(detail));
            list.child(if index > 0 {
                line.border_t_1().border_color(p.border_subtle)
            } else {
                line
            })
        })
}

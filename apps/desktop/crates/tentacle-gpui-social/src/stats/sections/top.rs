//! « CE QUE VOUS AVEZ LE PLUS REGARDÉ » : cinq affiches de tailles décroissantes, posées sur la même ligne —
//! films et séries mêlés, au temps passé. Puis les listes entières, une vignette par ligne.
use std::collections::HashMap;

use gpui::{App, Div, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled, div, prelude::*, px, size};
use serde_json::Value;
use tentacle_client::{StatsPage, StatsTitleRow};
use tentacle_gpui_kit::comeback;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{Icon, bench, icon, route, t, theme};

/// Les largeurs relatives (`grid-template-columns: 2fr 1.5fr 1.2fr 1fr 1fr`).
const SHARES: [f32; 5] = [2.0, 1.5, 1.2, 1.0, 1.0];
const GAP: f32 = 14.0;

/// Les titres les plus regardés, `(rangée, série)`, du plus au moins de temps.
fn ranked<'a>(stats: &'a StatsPage, raw: &Value) -> Vec<(&'a StatsTitleRow, bool)> {
    let seconds = |list: &str, rank: usize| raw[list][rank]["seconds"].as_f64().unwrap_or(0.0);
    let movies = stats.movie_list.iter().enumerate();
    let series = stats.top_series.iter().enumerate();
    let mut all: Vec<(f64, &StatsTitleRow, bool)> = movies
        .map(|(rank, row)| (seconds("movies", rank), row, false))
        .chain(series.map(|(rank, row)| (seconds("topSeries", rank), row, true)))
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter()
        .take(SHARES.len())
        .map(|(_, row, series)| (row, series))
        .collect()
}

/// Les identifiants du podium.
pub fn ids(stats: &StatsPage, raw: &Value) -> Vec<String> {
    ranked(stats, raw).into_iter().map(|(row, _)| row.id.clone()).collect()
}

fn named(row: &StatsTitleRow) -> String {
    match row.year {
        Some(year) => format!("{} ({year})", row.name),
        None => row.name.clone(),
    }
}

fn detail(row: &StatsTitleRow, series: bool) -> String {
    if series {
        format!("{} · {}", row.time, t!("stats:seriesEpisodes", count = row.episodes))
    } else {
        row.time.clone()
    }
}

/// L'affiche d'un titre à cette taille ; sans image, la pellicule.
fn poster(id: String, url: Option<&String>, width: Pixels, radius: Pixels) -> Div {
    let p = theme::palette();
    let height = width * 1.5;
    let boxed = div()
        .relative()
        .w(width)
        .h(height)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius)
        .overflow_hidden()
        .bg(p.surface_2);
    match url {
        Some(url) => boxed.child(
            ImageBox::new(ElementId::Name(id.into()), Some(url.clone()))
                .display_size(size(width, height))
                .rounded(radius),
        ),
        None => boxed.child(icon(Icon::FilmSlate, (width * 0.24).min(px(36.0)), p.text_tertiary)),
    }
}

fn open(id: &str) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static {
    let target = format!("/media/{id}");
    move |_, _, cx| route::navigate(target.as_str(), cx)
}

/// Le podium ; `None` : rien de regardé qui ait un nom.
pub fn podium(
    stats: &StatsPage,
    raw: &Value,
    posters: &HashMap<String, String>,
    room: Pixels,
    cx: &App,
) -> Option<impl IntoElement> {
    let titles = ranked(stats, raw);
    if titles.is_empty() {
        return None;
    }
    let p = theme::palette();
    // Une seule entrée garde sa largeur : elle ne devient pas une affiche de la taille de la page.
    let unit = (f32::from(room) - GAP * (SHARES.len() - 1) as f32) / SHARES.iter().sum::<f32>();
    let line = titles.into_iter().zip(SHARES).enumerate();
    Some(
        div()
            .flex()
            .items_end()
            .gap(px(GAP))
            .children(line.map(|(rank, ((row, series), share))| {
                let width = px((unit * share).floor());
                let group = SharedString::from(format!("stats-top-{rank}"));
                div()
                    .id(group.clone())
                    .w(width)
                    .flex_none()
                    .cursor_pointer()
                    .child(
                        poster(format!("stats-top-img-{rank}"), posters.get(&row.id), width, px(12.0))
                            .children(bench::probe(format!("stats.top.{rank}")))
                            .children(comeback::halo(&row.id, px(12.0), cx)),
                    )
                    .child(
                        div()
                            .mt(px(10.0))
                            .truncate()
                            .text_size(px(16.0))
                            .line_height(px(22.0))
                            .font_weight(theme::WEIGHT_650)
                            .text_color(p.text_primary)
                            .child(format!("{}. {}", rank + 1, row.name)),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.0))
                            .line_height(px(22.0))
                            .text_color(p.text_tertiary)
                            .child(detail(row, series)),
                    )
                    .hover(|style| style.opacity(0.92))
                    .on_click(open(&row.id))
            })),
    )
}

/// Une liste entière : la vignette, le nom et l'année, le temps.
pub fn list(rows: &[StatsTitleRow], series: bool, posters: &HashMap<String, String>) -> Div {
    let p = theme::palette();
    let kind = if series { "series" } else { "movie" };
    rows.iter().enumerate().fold(div().mx(px(-10.0)), |list, (rank, row)| {
        list.child(
            div()
                .id(SharedString::from(format!("stats-{kind}-{rank}")))
                .flex()
                .items_center()
                .gap(px(14.0))
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(14.0))
                .cursor_pointer()
                .hover(|style| style.bg(theme::palette().fill_subtle))
                .child(poster(
                    format!("stats-{kind}-img-{rank}"),
                    posters.get(&row.id),
                    px(34.0),
                    px(6.0),
                ))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(15.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(named(row)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(detail(row, series)),
                )
                .on_click(open(&row.id)),
        )
    })
}

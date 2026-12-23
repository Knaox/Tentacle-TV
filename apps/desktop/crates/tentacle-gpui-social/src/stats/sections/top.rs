//! « CE QUE VOUS AVEZ LE PLUS REGARDÉ » : cinq affiches de tailles décroissantes, posées sur la même ligne —
//! films et séries mêlés, au temps passé. Puis les listes entières, une vignette par ligne.
use std::collections::HashMap;

use gpui::{App, Div, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled, div, prelude::*, px, size};
use serde_json::Value;
use tentacle_client::{StatsPage, StatsTitleRow};
use tentacle_gpui_kit::comeback;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{Icon, bench, icon, route, t, theme};

use super::super::words::duration;

/// Les largeurs relatives (`grid-template-columns: 2fr 1.5fr 1.2fr 1fr 1fr`).
const SHARES: [f32; 5] = [2.0, 1.5, 1.2, 1.0, 1.0];
const GAP: f32 = 14.0;

/// Un titre classé : son temps sur la période, et s'il est une série.
struct Ranked<'a> {
    row: &'a StatsTitleRow,
    seconds: f64,
    series: bool,
}

/// Les titres les plus regardés, du plus au moins de temps.
fn ranked<'a>(stats: &'a StatsPage, raw: &Value) -> Vec<Ranked<'a>> {
    let seconds = |list: &str, rank: usize| raw[list][rank]["seconds"].as_f64().unwrap_or(0.0);
    let movies = stats.movie_list.iter().enumerate();
    let series = stats.top_series.iter().enumerate();
    let one = |row, seconds, series| Ranked { row, seconds, series };
    let mut all: Vec<Ranked> = movies
        .map(|(rank, row)| one(row, seconds("movies", rank), false))
        .chain(series.map(|(rank, row)| one(row, seconds("topSeries", rank), true)))
        .collect();
    all.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
    all.truncate(SHARES.len());
    all
}

/// Les identifiants du podium.
pub fn ids(stats: &StatsPage, raw: &Value) -> Vec<String> {
    ranked(stats, raw).iter().map(|one| one.row.id.clone()).collect()
}

fn named(row: &StatsTitleRow) -> String {
    match row.year {
        Some(year) => format!("{} ({year})", row.name),
        None => row.name.clone(),
    }
}

fn detail(row: &StatsTitleRow, seconds: f64, series: bool) -> String {
    let time = duration(seconds);
    if series {
        format!("{time} · {}", t!("stats:seriesEpisodes", count = row.episodes))
    } else {
        time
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
            .children(line.map(|(rank, (one, share))| {
                let width = px((unit * share).floor());
                let row = one.row;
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
                            .child(detail(row, one.seconds, one.series)),
                    )
                    .hover(|style| style.opacity(0.92))
                    .on_click(open(&row.id))
            })),
    )
}

/// Une liste entière : la vignette, le nom et l'année, le temps.
pub fn list(rows: &[StatsTitleRow], series: bool, raw: &Value, posters: &HashMap<String, String>) -> Div {
    let p = theme::palette();
    let source = if series { "topSeries" } else { "movies" };
    let seconds = |rank: usize| raw[source][rank]["seconds"].as_f64().unwrap_or(0.0);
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
                        .child(detail(row, seconds(rank), series)),
                )
                .on_click(open(&row.id)),
        )
    })
}

//! L'ANNÉE EN COULEURS (`.year` de la maquette) : une colonne par pas, sa hauteur le temps passé, ses
//! couleurs ce qu'on regardait. La règle est pure (`model.rs`), le dessin d'une seule passe (`paint.rs`).
//!
//! La couleur d'un titre vient de son affiche, déjà lue par l'app le plus souvent ; sinon une petite image
//! est lue, deux à la fois. Une vue à elle seule : le survol et les couleurs qui arrivent ne redessinent
//! pas la page.
mod hint;
pub mod model;
#[cfg(test)]
mod model_tests;
mod paint;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, MouseMoveEvent, ParentElement, Pixels, Render, Rgba, Styled,
    Task, Window, canvas, div, prelude::*, px,
};
use serde_json::Value;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose};
use tentacle_gpui_kit::motion::seen::seen;
use tentacle_gpui_kit::motion::spring::{COUNTS, slowed};
use tentacle_gpui_kit::theme::{self, Skin, ThemeMode, extract, oklch::oklch};
use tentacle_gpui_kit::{bench, device, engine, t};

use super::words::{duration, month_short};
use model::{Column, Frieze, Unit};
use paint::Bar;

/// La hauteur de la frise.
const HEIGHT: f32 = 250.0;
/// Au-dessous, une colonne n'a pas la place de ses bandes : elle prend la couleur de son titre principal.
const BANDS_FROM: f32 = 10.0;

pub struct YearChart {
    frieze: Frieze,
    skins: HashMap<String, Skin>,
    hovered: Option<usize>,
    /// La place de la frise à l'écran, relevée au dessin.
    area: Rc<Cell<Bounds<Pixels>>>,
    /// Lâchée, la lecture des couleurs s'arrête.
    reading: Option<Task<()>>,
}

impl YearChart {
    /// La frise d'une réponse ; `None` : elle n'en a pas.
    pub fn build(raw: &Value, cx: &mut App) -> Option<Entity<Self>> {
        let frieze = Frieze::of(raw, device::tz_offset_minutes())?;
        Some(cx.new(|cx| {
            let mut chart = Self {
                frieze,
                skins: HashMap::new(),
                hovered: None,
                area: Rc::default(),
                reading: None,
            };
            chart.read_colors(cx);
            chart
        }))
    }

    /// Les couleurs des titres qui ont une bande, et d'eux seuls.
    fn read_colors(&mut self, cx: &mut Context<Self>) {
        let mut shown: Vec<usize> = self
            .frieze
            .columns
            .iter()
            .flat_map(|column| column.bands.iter().map(|band| band.title))
            .collect();
        shown.sort_unstable();
        shown.dedup();
        let ids: Vec<String> = shown.iter().map(|rank| self.frieze.titles[*rank].id.clone()).collect();
        if ids.is_empty() || !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        self.reading = Some(cx.spawn(async move |chart, cx| {
            let found = crate::art::posters(client, ids, crate::art::THUMB).await;
            let (ids, urls): (Vec<String>, Vec<String>) = found.into_iter().unzip();
            let weak = chart.clone();
            let stream = cx.update(|cx| {
                extract::stream(urls, cx, move |lot, cx| {
                    let _ = weak.update(cx, |chart: &mut YearChart, cx| {
                        for (rank, skin) in lot {
                            chart.skins.insert(ids[rank].clone(), skin);
                        }
                        cx.notify();
                    });
                })
            });
            stream.await;
        }));
    }

    /// La couleur d'un titre ; tant qu'elle n'est pas lue, celle de l'inconnu.
    fn color(&self, title: usize, wide: bool) -> Rgba {
        match self.skins.get(&self.frieze.titles[title].id) {
            Some(skin) if theme::mode() == ThemeMode::Light => {
                oklch(skin.key_light.min(0.74), skin.key_chroma, skin.key_hue, 1.0)
            }
            Some(skin) => oklch(skin.key_light, skin.key_chroma, skin.key_hue, 1.0),
            None => unknown(wide),
        }
    }

    fn bar(&self, column: &Column, tallest: f64, wide: bool) -> Bar {
        let seconds = column.seconds();
        let mut bands = Vec::new();
        if seconds > 0.0 {
            if wide {
                bands.extend(
                    column
                        .bands
                        .iter()
                        .map(|band| (band.from, band.to, self.color(band.title, wide))),
                );
                let known = column.bands.last().map_or(0.0, |band| band.to);
                if known < 0.999 {
                    bands.push((known, 1.0, unknown(wide)));
                }
            } else {
                bands.push((
                    0.0,
                    1.0,
                    column
                        .main_title()
                        .map_or_else(|| unknown(wide), |title| self.color(title, wide)),
                ));
            }
        }
        Bar {
            height: if tallest > 0.0 { (seconds / tallest) as f32 } else { 0.0 },
            estimated: if seconds > 0.0 {
                (column.estimated / seconds) as f32
            } else {
                0.0
            },
            bands,
        }
    }

    fn point_at(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let area = self.area.get();
        let x = f32::from(event.position.x - area.origin.x);
        let hovered = paint::rank_at(x, self.frieze.columns.len(), f32::from(area.size.width));
        if hovered != self.hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    /// Le repère d'une colonne : le jour, le mois court, l'année.
    fn mark(&self, column: &Column) -> String {
        let mut parts = column.key.split('-');
        let (year, month, day) = (parts.next(), parts.next(), parts.next());
        let month = || month_short(month.and_then(|m| m.parse::<i64>().ok()).map_or(0, |m| (m - 1).max(0)));
        match self.frieze.unit {
            // Une année de jours se lit par ses mois.
            Unit::Day if self.frieze.columns.len() > 62 => month(),
            Unit::Day => format!("{} {}", day.unwrap_or_default().trim_start_matches('0'), month()),
            Unit::Month if self.frieze.columns.len() > 13 && column.key.ends_with("-01") => {
                year.unwrap_or_default().to_owned()
            }
            Unit::Month => month(),
            Unit::Year => year.unwrap_or_default().to_owned(),
        }
    }
}

/// Du temps dont on ne sait pas le titre : la couleur vive du thème, en veilleuse. Un trait d'un jour est si fin
/// qu'il lui en faut davantage.
fn unknown(wide: bool) -> Rgba {
    Rgba {
        a: if wide { 0.34 } else { 0.62 },
        ..theme::palette().accent
    }
}

impl Render for YearChart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let count = self.frieze.columns.len();
        let width = f32::from(self.area.get().size.width);
        let wide = width <= 0.0 || paint::span(0, count, width).1 >= BANDS_FROM;
        let peak = self.frieze.peak();
        let tallest = peak.map_or(0.0, |rank| self.frieze.columns[rank].seconds());
        let bars: Vec<Bar> = self.frieze.columns.iter().map(|c| self.bar(c, tallest, wide)).collect();
        let (hovered, page, floor) = (self.hovered, p.surface_0, p.fill_medium);
        let (area, entity) = (self.area.clone(), cx.entity_id());
        let key = mover::key(("stats.year", entity));
        let plot = canvas(
            move |bounds, _, cx| {
                // La largeur n'est connue qu'ici : la première image, ou une fenêtre redimensionnée.
                if area.replace(bounds).size.width != bounds.size.width {
                    cx.notify(entity);
                }
            },
            move |bounds, (), window, _| paint::paint(&bars, hovered, (page, floor), bounds, key, window),
        )
        .size_full();
        // La frise pousse du sol, de la première à la dernière colonne ; une autre période, elle repousse.
        let whole: Vec<u32> = self.frieze.columns.iter().map(|c| c.seconds() as u32).collect();
        let plot = seen(
            "stats-year-grows",
            whole,
            div().size_full().child(plot),
            move |_, _, window, cx| {
                for part in 0..paint::PARTS {
                    let from = Pose {
                        hidden: [1.0, 0.0, 0.0, 0.0],
                        ..Pose::REST
                    };
                    let wait = Duration::from_millis(14 * part as u64).mul_f32(slowed());
                    mover::leave_from(mover::key((key, part)), from, Go::with(COUNTS).after(wait), window, cx);
                }
            },
        );
        let mut marks = div()
            .relative()
            .mt(px(8.0))
            .h(px(18.0))
            .text_size(px(13.0))
            .text_color(p.text_tertiary);
        if width > 0.0 {
            for (rank, column) in self.frieze.columns.iter().enumerate() {
                if self.frieze.labelled(rank) {
                    let (left, span) = paint::span(rank, count, width);
                    // Le dernier repère ne sort pas de la frise.
                    let left = left.min(width - span.max(44.0));
                    let mark = div()
                        .absolute()
                        .left(px(left.max(0.0)))
                        .whitespace_nowrap()
                        .line_height(px(18.0));
                    marks = marks.child(mark.child(self.mark(column)));
                }
            }
        }
        let summit = peak.filter(|_| wide && hovered.is_none() && width > 0.0).map(|rank| {
            let (left, span) = paint::span(rank, count, width);
            let left = (left + span / 2.0 - 50.0).clamp(0.0, width - 100.0);
            div()
                .absolute()
                .left(px(left))
                .w(px(100.0))
                .top(px(-22.0))
                .text_center()
                .whitespace_nowrap()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(duration(tallest))
        });
        let hint = self
            .hovered
            .filter(|_| width > 0.0)
            .map(|rank| self.hint(rank, tallest, width));
        div()
            .pt(px(22.0))
            .child(
                div()
                    .id("stats-year")
                    .relative()
                    .children(bench::probe("stats.year"))
                    .h(px(HEIGHT))
                    .on_mouse_move(cx.listener(|chart, event, _, cx| chart.point_at(event, cx)))
                    .on_hover(cx.listener(|chart, inside: &bool, _, cx| {
                        if !inside && chart.hovered.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .child(plot)
                    .children(summit)
                    .children(hint),
            )
            .child(marks)
            .child(self.legend())
    }
}

impl YearChart {
    /// Ce que veulent dire les couleurs, et le temps qui n'a pas de place ici.
    fn legend(&self) -> impl IntoElement {
        let p = theme::palette();
        let columns = &self.frieze.columns;
        let measured = columns.iter().any(|column| column.measured > 0.0);
        let estimated = columns.iter().any(|column| column.estimated > 0.0);
        let known = columns.iter().any(|column| !column.bands.is_empty());
        let swatch = |fade: f32, label: String| {
            let color = Rgba {
                a: p.accent.a * fade,
                ..p.accent
            };
            div()
                .flex()
                .items_center()
                .gap(px(7.0))
                .child(div().size(px(10.0)).flex_none().rounded(px(3.0)).bg(color))
                .child(label)
        };
        let mut line = div().mt(px(12.0)).flex().flex_wrap().gap_x(px(18.0)).gap_y(px(4.0));
        if measured && estimated {
            line = line
                .child(swatch(1.0, t!("stats:legendMeasured")))
                .child(swatch(0.55, t!("stats:legendEstimated")));
        }
        if known {
            line = line.child(swatch(0.34, t!("stats:friezeUnknown")));
        }
        if self.frieze.undated > 0.0 {
            line = line.child(t!("stats:activityUndated", duration = duration(self.frieze.undated)));
        }
        line.text_size(px(13.0))
            .line_height(px(18.0))
            .text_color(p.text_tertiary)
    }
}

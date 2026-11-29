//! Les répartitions (`StatsDistributions.tsx`) : « Films, séries, animés » (une barre chacune, en
//! part du temps, puis les décennies sur la même carte) et « Vos écrans » (le temps MESURÉ par
//! application). Le pourcentage est celui du moteur (`format_percent`), la durée celle des records.
//! Écart : sans les icônes des appareils (téléviseur, téléphone…).
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px, relative};
use serde_json::Value;
use tentacle_client::{StatsLocale, stats_percent};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::{t, theme};

use super::records::duration;

pub(super) fn percent(share: f64) -> String {
    let locale = if i18n::current_lang() == Lang::Fr {
        StatsLocale::Fr
    } else {
        StatsLocale::En
    };
    stats_percent(share, locale)
}

/// Une barre (`HBarList`) : le libellé, la valeur en clair et son second chiffre, la jauge.
pub(super) fn bars(items: Vec<(String, f32, String, Option<String>)>) -> Div {
    bars_from(items, usize::MAX)
}

/// Les barres, celles à partir de `muted_from` en NEUTRE (`muted` : « autres », « inconnue »).
pub(super) fn bars_from(items: Vec<(String, f32, String, Option<String>)>, muted_from: usize) -> Div {
    let p = theme::palette();
    items.into_iter().enumerate().fold(
        div().flex().flex_col().gap(px(12.0)),
        |list, (index, (label, fill, value, secondary))| {
            let muted = index >= muted_from;
            let said = match secondary {
                Some(second) => format!("{value} · {second}"),
                None => value,
            };
            list.child(
                div()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap(px(12.0))
                            .text_size(px(14.0))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if muted { p.text_tertiary } else { p.text_primary })
                                    .child(label),
                            )
                            .child(div().flex_none().text_color(p.text_tertiary).child(said)),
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
                                    .w(relative(fill.clamp(0.0, 1.0)))
                                    .rounded(theme::RADIUS_PILL)
                                    .map(|gauge| {
                                        if muted {
                                            gauge.bg(p.fill_strong)
                                        } else {
                                            gauge.bg(theme::gauge_gradient())
                                        }
                                    }),
                            ),
                    ),
            )
        },
    )
}

/// « Films, séries, animés », puis les décennies ; `None` : rien à dire.
pub fn mix(raw: &Value) -> Option<Div> {
    let p = theme::palette();
    let seconds = |value: &Value| value.as_f64().unwrap_or(0.0);
    let split = &raw["split"];
    let parts: Vec<(&str, f64)> = [
        ("movies", seconds(&split["movieSeconds"])),
        ("series", seconds(&split["seriesSeconds"])),
        ("anime", seconds(&split["animeSeconds"])),
    ]
    .into_iter()
    .filter(|(_, s)| *s > 0.0)
    .collect();
    let split_total: f64 = parts.iter().map(|(_, s)| s).sum();
    let decades = raw["decades"].as_array().cloned().unwrap_or_default();
    if parts.is_empty() && decades.is_empty() {
        return None;
    }
    let total = seconds(&raw["totals"]["seconds"]);
    let mut card = div();
    if !parts.is_empty() {
        card = card.child(bars(
            parts
                .iter()
                .map(|(key, s)| {
                    (
                        t!(&format!("stats:split_{key}")),
                        (*s / split_total) as f32,
                        percent(*s / split_total),
                        Some(duration(*s)),
                    )
                })
                .collect(),
        ));
    }
    if !decades.is_empty() {
        let max = decades.iter().map(|d| seconds(&d["seconds"])).fold(0.0_f64, f64::max);
        let rows = decades
            .iter()
            .map(|d| {
                let s = seconds(&d["seconds"]);
                (
                    t!("stats:decadeLabel", decade = d["decade"].as_i64().unwrap_or(0)),
                    if max > 0.0 { (s / max) as f32 } else { 0.0 },
                    duration(s),
                    (total > 0.0).then(|| percent(s / total)),
                )
            })
            .collect();
        card = card.child(
            div()
                .when_some_border(!parts.is_empty())
                .child(
                    div()
                        .mb(px(12.0))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(t!("stats:decadesTitle")),
                )
                .child(bars(rows)),
        );
    }
    Some(card)
}

/// « Vos écrans » ; `None` : rien de mesuré.
pub fn devices(raw: &Value) -> Option<Div> {
    let list = raw["devices"].as_array()?;
    let seconds = |value: &Value| value["seconds"].as_f64().unwrap_or(0.0);
    let total: f64 = list.iter().map(seconds).sum();
    if total <= 0.0 {
        return None;
    }
    let max = list.iter().map(seconds).fold(0.0_f64, f64::max);
    Some(bars(
        list.iter()
            .map(|d| {
                let device = d["device"].as_str().unwrap_or("other");
                let label = match (device, d["client"].as_str()) {
                    ("other", Some(client)) => client.to_owned(),
                    _ => t!(&format!("stats:device_{device}")),
                };
                let s = seconds(d);
                (label, (s / max) as f32, percent(s / total), Some(duration(s)))
            })
            .collect(),
    ))
}

/// Le filet qui sépare les décennies de la répartition (`mt-6 border-t pt-5`).
trait Separated {
    fn when_some_border(self, on: bool) -> Self;
}

impl Separated for Div {
    fn when_some_border(self, on: bool) -> Self {
        if on {
            self.mt(px(24.0))
                .pt(px(20.0))
                .border_t_1()
                .border_color(theme::palette().border_subtle)
        } else {
            self
        }
    }
}

//! Le RÉGLAGE de la transition douce dans la bulle du dock — `shell/crossfade/CrossfadeDial.tsx` et
//! `CrossfadeGraph.tsx` : la valeur en mots (teinte franche allumée), « Couper » / « Activer », le DESSIN du
//! fondu (le titre qui part, violet, s'efface pendant que le suivant, rose, arrive — les chemins du moteur,
//! `page` › `crossfade`, 240 × 56), « Sortant » / « Entrant », la réglette à douze crans (coupée, puis 2 → 12 s),
//! et l'aide.

use gpui::{AnyElement, App, PathBuilder, canvas, div, point, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::{components, engine, t, theme::WEIGHT_SEMIBOLD};

use super::crossfade_chip::Chip;
use crate::data::door;
use crate::theme as oc;
use crate::views::settings_crossfade::{set_ms, stored_ms};

/// Les crans de la réglette (`CROSSFADE_STOPS_S`) : coupée, puis 2 → 12 s.
const STOPS_S: [f64; 12] = [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
const GRAPH: (f32, f32) = (240.0, 56.0);

fn stop_index(ms: f64) -> usize {
    STOPS_S
        .iter()
        .position(|stop| (stop * 1000.0 - ms).abs() < 1.0)
        .unwrap_or(4)
}

/// Les chemins du dessin pour cette durée ; demandés au moteur la première fois.
fn shape_of(ms: f64, cx: &mut App) -> Option<(String, String)> {
    let chip = cx.default_global::<Chip>();
    if let Some((_, out, inc)) = chip.shapes.iter().find(|(at, _, _)| (*at - ms).abs() < 1.0) {
        return Some((out.clone(), inc.clone()));
    }
    if chip.asked != Some(ms) {
        chip.asked = Some(ms);
        let client = engine::client(cx);
        cx.spawn(async move |cx| {
            let ask = json!({ "type": "page", "op": "crossfade", "ms": ms, "width": GRAPH.0, "height": GRAPH.1 });
            let told = door::ask(&client, ask).await.ok();
            cx.update(|cx| {
                if let Some(view) = told.as_ref().map(|told| &told["crossfade"]) {
                    let paths = (view["outgoing"].as_str(), view["incoming"].as_str());
                    if let (Some(out), Some(inc)) = paths {
                        cx.default_global::<Chip>()
                            .shapes
                            .push((ms, out.to_owned(), inc.to_owned()));
                    }
                }
                crate::components::fade::poke(cx);
            });
        })
        .detach();
    }
    None
}

/// Un chemin « M x y L x y … Z » du moteur, en figure GPUI à la place `origin`, à l'échelle `scale`.
fn path_of(svg: &str, origin: gpui::Point<gpui::Pixels>, scale: f32) -> Option<gpui::Path<gpui::Pixels>> {
    let mut builder = PathBuilder::fill();
    let mut numbers = svg.split_whitespace();
    while let Some(word) = numbers.next() {
        let (verb, x) = word.split_at(
            word.find(|c: char| c.is_ascii_digit() || c == '-')
                .unwrap_or(word.len()),
        );
        if verb == "Z" {
            builder.close();
            continue;
        }
        let x: f32 = x.parse().ok()?;
        let y: f32 = numbers.next()?.parse().ok()?;
        let at = point(origin.x + px(x * scale), origin.y + px(y * scale));
        if verb == "M" {
            builder.move_to(at);
        } else {
            builder.line_to(at);
        }
    }
    builder.build().ok()
}

fn graph(shape: Option<(String, String)>) -> AnyElement {
    let night = oc::palette();
    let (out_ink, in_ink) = (night.accent, night.base.brand_accent_light);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let Some((out, inc)) = shape.as_ref() else { return };
            let scale = f32::from(bounds.size.width) / GRAPH.0;
            for (svg, mut ink) in [(out, out_ink), (inc, in_ink)] {
                ink.a = 0.6;
                if let Some(path) = path_of(svg, bounds.origin, scale) {
                    window.paint_path(path, ink);
                }
            }
        },
    )
    .w_full()
    .h(px(GRAPH.1))
    .into_any_element()
}

pub(super) fn dial(cx: &mut App) -> AnyElement {
    let night = oc::palette();
    let p = night.base;
    let ms = stored_ms(cx);
    let on = ms > 0.0;
    if on {
        cx.default_global::<Chip>().last_on = Some(ms);
    }
    let last_on = cx.default_global::<Chip>().last_on.unwrap_or(5_000.0);
    let index = stop_index(ms);
    let label = if on {
        t!("octaveShell:crossfade.seconds", count = (ms / 1000.0) as i64)
    } else {
        t!("octaveShell:crossfade.off")
    };
    let small = |text: String| div().text_size(px(12.0)).text_color(p.text_tertiary).child(text);
    let shape = shape_of(ms, cx);
    div()
        .w_72()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(t!("octaveShell:crossfade.label")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(if on { night.accent } else { p.text_tertiary })
                                .child(label),
                        ),
                )
                .child(
                    div()
                        .id("octave-crossfade-toggle")
                        .h_8()
                        .flex()
                        .flex_none()
                        .items_center()
                        .rounded_full()
                        .px_3()
                        .bg(p.fill_soft)
                        .text_xs()
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .cursor_pointer()
                        .hover(move |style| style.bg(p.fill_strong))
                        .child(t!(if on {
                            "octaveShell:crossfade.turnOff"
                        } else {
                            "octaveShell:crossfade.turnOn"
                        }))
                        .on_click(move |_, _, cx| set_ms(if on { 0.0 } else { last_on }, cx)),
                ),
        )
        .child(
            div().child(graph(shape)).child(
                div()
                    .mt_1()
                    .flex()
                    .justify_between()
                    .child(small(t!("octaveShell:crossfade.outgoing")))
                    .child(small(t!("octaveShell:crossfade.incoming"))),
            ),
        )
        .child(
            div()
                .child(
                    components::Range::new("octave-crossfade-dial", index as f32, 0.0..=(STOPS_S.len() - 1) as f32)
                        .step(1.0)
                        .on_change(|at, _, cx| {
                            let stop = STOPS_S[(at.round() as usize).min(STOPS_S.len() - 1)];
                            set_ms(stop * 1000.0, cx);
                        }),
                )
                .child(
                    div()
                        .mt_1()
                        .flex()
                        .justify_between()
                        .font_weight(WEIGHT_SEMIBOLD)
                        .child(small(t!("octaveShell:crossfade.off")).when(!on, |text| text.text_color(night.accent)))
                        .child(small(t!("octaveShell:crossfade.seconds", count = 12))),
                ),
        )
        .child(
            div()
                .text_xs()
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(t!(if on {
                    "octaveShell:crossfade.controlHint"
                } else {
                    "octaveShell:crossfade.controlOff"
                })),
        )
        .into_any_element()
}

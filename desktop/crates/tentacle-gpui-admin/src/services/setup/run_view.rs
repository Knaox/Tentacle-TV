//! Un passage d'installation des greffons, en mots simples (`SegmentRunView.tsx`) : les étapes
//! pendant qu'il tourne, puis un mot par greffon, le redémarrage, les réglages. Jamais la couleur
//! seule : chaque ligne porte son picto et sa phrase.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::SetupSection;
use super::run::{PLUGINS, STEPS, in_place, step_state};

fn small(text: String, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

fn mark(state: &str) -> gpui::Svg {
    let p = theme::palette();
    match state {
        "done" => icon(Icon::CheckCircle, px(16.0), p.status_success_fg),
        "warning" => icon(Icon::WarningCircle, px(16.0), p.status_warning_fg),
        "running" => icon(Icon::CircleNotchBold, px(16.0), p.text_secondary),
        _ => icon(Icon::CircleNotch, px(16.0), p.text_quaternary),
    }
}

impl SetupSection {
    pub(super) fn run_view(&self) -> Option<Div> {
        let p = theme::palette();
        let run = self.run.as_ref().filter(|run| run.running || run.finished)?;
        let mut view = div()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0));
        if run.running {
            for step in STEPS {
                let state = step_state(run, step);
                view = view.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_size(px(14.0))
                        .text_color(if state == "pending" {
                            p.text_tertiary
                        } else {
                            p.text_primary
                        })
                        .child(mark(state))
                        .child(t!(&format!("segmentPlugins:phase_{step}"))),
                );
            }
            return Some(view);
        }
        if let Some(error) = &run.error {
            return Some(
                view.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.0))
                        .text_size(px(14.0))
                        .text_color(p.status_warning_fg)
                        .child(mark("warning"))
                        .child(t!(&format!("segmentPlugins:error_{error}"))),
                ),
            );
        }
        for ((key, _), outcome) in PLUGINS.iter().zip(&run.outcomes) {
            let placed = in_place(outcome.as_deref());
            let color = match placed {
                Some(true) => p.status_success_fg,
                Some(false) => p.status_warning_fg,
                None => p.text_tertiary,
            };
            let word = outcome.clone().unwrap_or_else(|| "waiting".to_owned());
            view = view.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .text_size(px(14.0))
                    .child(mark(match placed {
                        Some(true) => "done",
                        Some(false) => "warning",
                        None => "pending",
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(t!(&format!("segmentPlugins:plugin_{key}"))),
                            )
                            .child(
                                div()
                                    .text_color(color)
                                    .child(t!(&format!("segmentPlugins:outcome_{word}"))),
                            ),
                    ),
            );
        }
        if let Some(restart) = &run.restart {
            view = view.child(small(t!(&format!("segmentPlugins:restart_{restart}")), p.text_tertiary));
        }
        if let Some(configured) = run.configured {
            view = view.child(small(
                t!(if configured {
                    "segmentPlugins:configured_true"
                } else {
                    "segmentPlugins:configured_false"
                }),
                if configured {
                    p.text_tertiary
                } else {
                    p.status_warning_fg
                },
            ));
        }
        Some(view)
    }
}

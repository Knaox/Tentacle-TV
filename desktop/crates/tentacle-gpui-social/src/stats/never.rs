//! « Vos statistiques commencent ici » — `StatsNeverWatched` (`CollectionEmpty`) : jamais rien vu,
//! l'état vide porte son propre titre (la page n'a pas d'en-tête) : la pastille d'icône, le titre,
//! la promesse, les trois étapes numérotées, « Parcourir la bibliothèque ».
use gpui::{App, Div, ParentElement, Styled, div, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon, route, t};

pub fn never_watched() -> Div {
    let p = theme::palette();
    let steps = [
        (Icon::Clock, t!("stats:emptyStepTime")),
        (Icon::Moon, t!("stats:emptyStepRhythm")),
        (Icon::Sparkle, t!("stats:emptyStepTaste")),
    ];
    div()
        .mx_auto()
        .max_w(px(672.0))
        .px(px(16.0))
        .pt(px(64.0))
        .pb(px(96.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(24.0))
        .text_center()
        .child(
            div()
                .size(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_2XL)
                .bg(p.surface_2)
                .child(icon(Icon::ChartBar, px(28.0), p.text_secondary)),
        )
        .child(
            div()
                .max_w(px(448.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_scale(theme::DISPLAY_3)
                        .text_color(p.text_primary)
                        .child(t!("stats:emptyTitle")),
                )
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(24.0))
                        .text_color(p.text_secondary)
                        .child(t!("stats:emptyBody")),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(12.0))
                .children(steps.into_iter().enumerate().map(|(index, (glyph, label))| {
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(8.0))
                        .px(px(16.0))
                        .py(px(12.0))
                        .rounded(theme::RADIUS_LG)
                        .bg(p.surface_2)
                        .text_left()
                        .child(
                            div()
                                .size(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(theme::RADIUS_MD)
                                .bg(p.fill_soft)
                                .child(icon(glyph, px(16.0), p.text_secondary)),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(p.text_secondary)
                                .child(
                                    div()
                                        .font_weight(WEIGHT_SEMIBOLD)
                                        .text_color(p.text_tertiary)
                                        .child(format!("{}.", index + 1)),
                                )
                                .child(label),
                        )
                })),
        )
        .child(
            Button::new("stats-never-browse", t!("stats:emptyCta"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::Compass)
                .on_click(|_, _, cx: &mut App| route::navigate("/", cx)),
        )
}

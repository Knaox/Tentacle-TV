//! LA SCÈNE en attente : à sa taille, ses mots, ses boutons et sa bande en creux.
use gpui::{Div, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::skeleton as block;
use tentacle_gpui_kit::theme::{self, TitleSize};
use tentacle_gpui_kit::{page, rail};

use super::layout::{STRIP_GAP, layout};

pub fn skeleton(window: &Window) -> Div {
    let content = f32::from(page::width(window) - rail::GUTTER_LEFT - rail::GUTTER_RIGHT);
    let line = f32::from(theme::title(TitleSize::D0, window).line_height);
    let at = layout(content, f32::from(page::height(window)), line, 5);
    let name = |part: &str, index: usize| SharedString::from(format!("scene-skeleton-{part}-{index}"));
    let bar = |index: usize, width: f32, height: f32, radius| {
        block(name("bar", index), px(width.min(content)), px(height), radius)
    };
    let thumbs =
        (0..at.visible).map(|index| block(name("thumb", index), px(at.thumb), px(at.thumb * 9.0 / 16.0), px(12.0)));
    div()
        .w_full()
        .h(px(at.height))
        // En clair, la scène à venir est sombre : elle l'est déjà, rien ne basculera à son arrivée.
        .bg(theme::palette().surface_0)
        .flex_none()
        .flex()
        .flex_col()
        .justify_end()
        .pl(page::bleed() + rail::GUTTER_LEFT)
        .pr(page::bleed_right() + rail::GUTTER_RIGHT)
        .pb(px(at.foot))
        .child(bar(0, 420.0, line * 0.8, theme::RADIUS_LG))
        .child(div().mt(px(20.0)).child(bar(1, 300.0, 18.0, theme::RADIUS_SM)))
        .child(div().mt(px(16.0)).child(bar(2, 520.0, 18.0, theme::RADIUS_SM)))
        .child(
            div()
                .mt(px(24.0))
                .flex()
                .gap(px(10.0))
                .child(bar(3, 158.0, 52.0, theme::RADIUS_PILL))
                .child(bar(4, 139.0, 52.0, theme::RADIUS_PILL)),
        )
        .child(
            div()
                .mt(px(at.strip_top))
                .mb(px(super::layout::THUMB_FOOT))
                .flex()
                .gap(px(STRIP_GAP))
                .children(thumbs),
        )
}

//! LES ÉTATS SANS CHIFFRES : jamais rien vu (la promesse, ses trois étapes, la bibliothèque), rien sur
//! cette période, serveur qui n'a pas répondu.
use gpui::{AnyElement, App, Div, ParentElement, Pixels, Styled, div, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::super::look::{pan, rows};
use gpui::IntoElement;

/// Un titre de page, une phrase, un geste.
fn message(head: String, said: String, act: impl IntoElement, room: Pixels) -> Div {
    div()
        .child(title(head, TitleSize::D1).max_width(room).lines(3))
        .child(
            div()
                .mt(px(16.0))
                .max_w(px(560.0))
                .text_size(px(17.0))
                .line_height(px(26.0))
                .text_color(theme::palette().text_secondary)
                .child(said),
        )
        .child(div().mt(px(26.0)).flex().child(act))
}

/// « Vos statistiques commencent ici » : jamais rien vu.
pub fn never_watched(room: Pixels, per_row: u16) -> Div {
    let p = theme::palette();
    let steps = [
        (Icon::Clock, t!("stats:emptyStepTime")),
        (Icon::Moon, t!("stats:emptyStepRhythm")),
        (Icon::Sparkle, t!("stats:emptyStepTaste")),
    ];
    let steps = steps.into_iter().map(|(glyph, said)| {
        pan()
            .child(icon(glyph, px(24.0), p.accent))
            .child(
                div()
                    .mt(px(14.0))
                    .text_size(px(16.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(said),
            )
            .into_any_element()
    });
    let browse = Button::new("stats-never-browse", t!("stats:emptyCta"))
        .variant(ButtonVariant::Play)
        .size(ButtonSize::Large)
        .icon(Icon::Compass)
        .on_click(|_, _, cx: &mut App| route::navigate("/", cx));
    message(t!("stats:emptyTitle"), t!("stats:emptyBody"), browse, room)
        .child(rows(steps.collect(), per_row).mt(px(56.0)))
}

/// Rien sur cette période : « Voir depuis le début ».
pub fn period(show_all: AnyElement) -> Div {
    div()
        .mt(px(56.0))
        .child(title(t!("stats:periodEmptyTitle"), TitleSize::D2))
        .child(
            div()
                .mt(px(10.0))
                .text_size(px(16.0))
                .text_color(theme::palette().text_secondary)
                .child(t!("stats:periodEmptyBody")),
        )
        .child(div().mt(px(22.0)).flex().child(show_all))
}

/// Le serveur n'a pas pu les calculer.
pub fn failed(retry: AnyElement, room: Pixels) -> Div {
    message(t!("stats:errorTitle"), t!("stats:errorBody"), retry, room)
}

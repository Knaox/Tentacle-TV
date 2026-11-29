//! Le fichier GARDÉ a disparu (`MediaMissingScreen.tsx`) : écran dédié, à la place du lecteur.
//! C'est une erreur de MÉDIA, mpv n'y est pour rien. « Réessayer » rouvre le titre (fichier revenu :
//! sur le disque ; disparu : en streaming si le serveur est joignable) ; « Retour » rend la fiche.
//! Fond noir plein, pilules en dur (ivoire, voile clair) : le canevas reste noir quel que soit le thème.

use gpui::{Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled, div, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{bench, t};

fn pill(button: Stateful<Div>) -> Stateful<Div> {
    button
        .min_h(px(44.0))
        .px(px(24.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
}

/// L'écran ; les gestes se posent sur `retry` et `back`.
pub fn media_missing(retry: Stateful<Div>, back: Stateful<Div>) -> impl IntoElement {
    let retry = pill(retry)
        .bg(hex(0xF4F2EE))
        .hover(|style| style.bg(hex(0xFFFFFF)))
        .font_weight(WEIGHT_BOLD)
        .text_color(hex(0x131315))
        .child(SharedString::from(t!("player:retry")))
        .children(bench::probe("player.media-missing-retry"));
    let back = pill(back)
        .bg(hex_alpha(0xFFFFFF, 0.14))
        .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.22)))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(hex(0xFFFFFF))
        .child(SharedString::from(t!("common:back")))
        .children(bench::probe("player.media-missing-back"));
    div()
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .px(px(32.0))
        .bg(hex(0x000000))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(20.0))
                .line_height(px(28.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(hex(0xFFFFFF))
                .child(SharedString::from(t!("player:mediaMissingTitle"))),
        )
        .child(
            div()
                .max_w(px(576.0))
                .text_center()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(hex_alpha(0xFFFFFF, 0.7))
                .child(SharedString::from(t!("player:mediaMissingHint"))),
        )
        .child(div().mt(px(8.0)).flex().gap(px(12.0)).child(retry).child(back))
}

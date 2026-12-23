//! Le fichier GARDÉ a disparu : un écran à lui, à la place du lecteur. C'est une erreur de MÉDIA, mpv n'y
//! est pour rien. « Réessayer » rouvre le titre (fichier revenu : sur le disque ; disparu : en streaming
//! si le serveur est joignable) ; « Retour » rend la fiche.

use gpui::{Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled, Window, div, px};
use tentacle_gpui_kit::components::TitleSize;
use tentacle_gpui_kit::{bench, t};

use super::buttons::pill;
use super::poster::{big_title, poster, words};
use super::tokens::{INLINE, fg_2};

/// L'écran ; les gestes se posent sur `retry` et `back`.
pub fn media_missing(
    image: Option<String>,
    retry: Stateful<Div>,
    back: Stateful<Div>,
    window: &Window,
) -> impl IntoElement {
    let retry =
        pill(retry, SharedString::from(t!("player:retry")), true).children(bench::probe("player.media-missing-retry"));
    let back =
        pill(back, SharedString::from(t!("common:back")), false).children(bench::probe("player.media-missing-back"));
    let words = words(INLINE + px(6.0))
        .child(big_title(t!("player:mediaMissingTitle"), TitleSize::D2, window))
        .child(
            div()
                .mt(px(14.0))
                .max_w(px(640.0))
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(fg_2())
                .child(SharedString::from(t!("player:mediaMissingHint"))),
        )
        .child(div().mt(px(22.0)).flex().gap(px(8.0)).child(retry).child(back));
    poster("player-missing-poster", image, window.viewport_size(), 0.62)
        .occlude()
        .child(words)
}

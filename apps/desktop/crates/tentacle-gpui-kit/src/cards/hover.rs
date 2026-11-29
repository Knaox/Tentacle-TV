//! La COQUE du survol — `CardHoverShell.tsx` : le dessin UNIQUE de toutes les cartes.
//!
//!   1. un VOILE qui assombrit la carte par le bas (`--card-hover-veil`) ;
//!   2. le GROUPE du bas, étoiles puis plateau : centré et pleine largeur sur une affiche
//!      (`poster`, `reco`), rangé dans le coin bas-droit d'une vignette 16:9 (`landscape`).
//!
//! RIEN au centre de l'image. Montée au survol seulement (jamais laissée à `opacity: 0`) : le
//! fondu ne touche que l'opacité (`.card-hover-rise`, 200 ms à l'entrée, 65 % à la sortie).
use std::time::Duration;

use gpui::{AnyElement, Div, div, linear_color_stop, linear_gradient, prelude::*};

use super::clip::CardClip;
use super::frame::Scale;
use crate::theme;

/// `--reveal-ms` de la coque : 200 ms à l'entrée.
pub const REVEAL_IN: Duration = Duration::from_millis(200);
/// La sortie part plus vite qu'elle n'est venue (65 %) : le curseur est déjà sur la carte suivante.
pub const REVEAL_OUT: Duration = Duration::from_millis(130);

/// `--card-hover-veil` : `linear-gradient(rgba(0,0,0,.1) 0%, rgba(0,0,0,.3) 38%, rgba(0,0,0,.9)
/// 100%)` — trois arrêts, donc deux calques à deux arrêts posés bout à bout (GPUI n'en sait que deux).
/// Chacun porte les coins de la carte qu'il touche (`CardClip`) ; `above_band` : le voile s'arrête
/// au-dessus d'un bandeau d'état (son bas tombe sur le bandeau, pas sur un bord).
pub fn hover_veil(clip: CardClip, above_band: bool) -> Div {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
    let foot = if above_band {
        div().absolute().bottom_0().left_0().right_0().h(gpui::relative(0.62))
    } else {
        clip.bottom(gpui::relative(0.62))
    };
    div()
        .absolute()
        .inset_0()
        .child(
            clip.top(gpui::relative(0.38))
                .bg(linear_gradient(180.0, stop(0.1, 0.0), stop(0.3, 1.0))),
        )
        .child(foot.bg(linear_gradient(180.0, stop(0.3, 0.0), stop(0.9, 1.0))))
}

/// La coque : `corner` range le groupe dans le coin bas-droit (vignette 16:9) ; sinon il est
/// centré, pleine largeur (affiche). `opacity` : l'avancée du fondu (0 → 1).
pub fn hover_shell(s: Scale, corner: bool, opacity: f32, group: impl IntoIterator<Item = AnyElement>) -> Div {
    let column = div()
        .absolute()
        .bottom_0()
        .flex()
        .flex_col()
        .gap(s.px(6.0))
        .pb(s.px(12.0));
    let column = if corner {
        column.right_0().items_end().px(s.px(10.0))
    } else {
        column.left_0().right_0().items_center().px(s.px(4.0))
    };
    div()
        .absolute()
        .inset_0()
        .opacity(opacity)
        .child(hover_veil(CardClip::new(theme::RADIUS_LG), false))
        .child(column.children(group))
}

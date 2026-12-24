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

/// Le voile du survol (`.gt`) : le bas de l'affiche s'assombrit sous ses gestes, le haut reste à l'image.
/// Il porte les coins de la carte (`CardClip`) ; `above_band` : il s'arrête au-dessus d'un bandeau d'état
/// (son bas tombe sur le bandeau, pas sur un bord).
pub fn hover_veil(clip: CardClip, above_band: bool) -> Div {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(0x0A0912, alpha), at);
    let foot = if above_band {
        div().absolute().bottom_0().left_0().right_0().h(gpui::relative(0.5))
    } else {
        clip.bottom(gpui::relative(0.5))
    };
    div()
        .absolute()
        .inset_0()
        .child(foot.bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.92, 1.0))))
}

/// Le voile d'une seule ligne de gestes : le pied de l'image, jamais son milieu.
fn slim_veil(clip: CardClip, above_band: bool) -> Div {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(0x0A0912, alpha), at);
    let foot = if above_band {
        div().absolute().bottom_0().left_0().right_0().h(gpui::px(SLIM))
    } else {
        clip.bottom(gpui::px(SLIM))
    };
    let shade = foot.bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.88, 0.75)));
    div().absolute().inset_0().child(shade)
}

/// Ce qu'une coque montre : voir `hover_shell`.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub corner: bool,
    pub foot: f32,
    pub veil: f32,
    /// Une ligne de gestes au pied de l'image, l'affiche reste à lire au-dessus.
    pub slim: bool,
}

/// La hauteur assombrie sous une seule ligne de gestes.
const SLIM: f32 = 66.0;

/// La coque : `corner` range le groupe dans le coin bas-droit (vignette 16:9) ; sinon il est
/// centré, pleine largeur (affiche). `foot` : la hauteur d'un bandeau posé au pied de l'image, qu'elle laisse
/// voir. `veil` : son voile, qui s'efface devant une bande-annonce. `opacity` : l'avancée du fondu (0 → 1).
pub fn hover_shell(
    s: Scale,
    Shell {
        corner,
        foot,
        veil,
        slim,
    }: Shell,
    opacity: f32,
    group: impl IntoIterator<Item = AnyElement>,
) -> Div {
    let column = div()
        .absolute()
        .bottom_0()
        .flex()
        .flex_col()
        .gap(s.px(8.0))
        // Le groupe monte de 8 points en paraissant.
        .pb(s.px(10.0 - 8.0 * (1.0 - opacity)));
    let column = if corner {
        column.right_0().items_end().px(s.px(10.0))
    } else {
        column.left_0().right_0().items_center().px(s.px(4.0))
    };
    let clip = CardClip::new(theme::RADIUS_LG);
    clip.above(gpui::px(foot))
        .opacity(opacity)
        .children((veil > 0.001).then(|| {
            let shade = if slim {
                slim_veil(clip, foot > 0.0)
            } else {
                hover_veil(clip, foot > 0.0)
            };
            shade.opacity(veil)
        }))
        .child(column.children(group))
}

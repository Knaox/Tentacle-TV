//! L'ATTENTE du lecteur : l'image du titre, son nom en grand, et — à la place exacte où le ruban
//! paraîtra — le même ruban en veilleuse, qu'une lueur parcourt. Quand la première image arrive, rien
//! ne saute : le ruban s'allume là où on le regardait. Le retour est déjà à sa place.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, IntoElement, ParentElement, Pixels, SharedString, Size, Styled, Window, div,
    linear_color_stop, linear_gradient, px, relative,
};
use tentacle_gpui_kit::components::TitleSize;
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::ribbon::RibbonSource;
use tentacle_gpui_kit::theme::{self, hex_alpha};

use super::poster::{Backdrop, big_title, dusk, line, words};
use super::timeline::waiting;
use super::tokens::{EDGE, INLINE, ROUND, ROW_GAP, panel_bottom};

/// Un passage de la lueur ; mouvement réduit : bien plus lent.
const PASS: Duration = Duration::from_millis(1400);
const SLOW_PASS: Duration = Duration::from_millis(5000);

pub struct Loading {
    pub size: Size<Pixels>,
    pub poster: Backdrop,
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    pub ribbon: Option<RibbonSource>,
    /// De 0 (l'image en pleine lumière) à 1 (elle a baissé, le titre se lit) : voir `stage/passage.rs`.
    pub night: f32,
}

/// La couche d'attente, OPAQUE : rien de la vidéo ne paraît dessous.
pub fn loading(view: Loading, window: &Window) -> Div {
    let bar = div()
        .absolute()
        .left(INLINE)
        .right(INLINE)
        // Le pied des commandes : sa marge, ses ronds, son écart.
        .bottom(EDGE + ROUND + ROW_GAP)
        .child(waiting(view.ribbon, glow("player-waiting", 0.5)));
    let words = words(panel_bottom() + px(18.0))
        .gap(px(10.0))
        .opacity(view.night)
        .children(view.title.map(|title| big_title(title, TitleSize::D1, window)))
        .children(view.subtitle.map(line));
    dusk("player-loading-poster", view.poster, view.size, 0.3, view.night)
        .child(words)
        .child(bar)
}

/// La lueur qui parcourt une barre de gauche à droite, sans fin : un quart de sa largeur.
fn glow(id: &'static str, strength: f32) -> impl IntoElement {
    let pass = if device::reduced_motion() { SLOW_PASS } else { PASS };
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(relative(0.25))
        .bg(linear_gradient(
            90.0,
            linear_color_stop(hex_alpha(0xFFFFFF, 0.0), 0.0),
            linear_color_stop(hex_alpha(0xFFFFFF, strength), 1.0),
        ))
        .with_animation(
            id,
            Animation::new(pass)
                .repeat()
                .with_easing(theme::cubic_bezier(0.4, 0.0, 0.2, 1.0)),
            |segment, t| segment.left(relative(-0.25 + 1.25 * t)),
        )
}

/// La barre d'attente de la fenêtre PiP : trois points, la même lueur.
pub(crate) fn loading_bar() -> impl IntoElement {
    div()
        .relative()
        .w_full()
        .h(px(3.0))
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.2))
        .child(glow("pip-waiting", 1.0))
}

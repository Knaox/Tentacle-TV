//! Le CACHE du PiP dans la page (L-2 ; règle et raisons : `pip/cover.rs`) : un calque de racine,
//! au-dessus de tout ce que la page dessine — la fenêtre PiP est au-dessus de tout, avis et modales
//! compris —, OPAQUE au pointeur (`occlude` : ni survol, ni clic, ni molette dessous), curseur
//! flèche, exactement à la place du PiP. Rien n'y est peint.

use gpui::{AnyElement, App, CursorStyle, InteractiveElement, IntoElement, ParentElement, Styled, Window, div};
use tentacle_gpui_kit::layers;

use super::super::GlobalStage;

/// Au-dessus des avis et des écrans de racine (`layers::TOAST + 90` au plus) : le PiP les couvre.
const RANK: u16 = layers::TOAST + 100;

pub(super) fn register(cx: &mut App) {
    layers::register(cx, RANK, layer);
}

fn layer(_: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let stage = cx.try_global::<GlobalStage>()?.0.read(cx);
    let playing = stage.playing.as_ref().filter(|_| stage.in_pip())?;
    let at = playing.player.read(cx).pip_cover()?;
    Some(
        div()
            .id("pip-cover")
            .absolute()
            .left(at.origin.x)
            .top(at.origin.y)
            .w(at.size.width)
            .h(at.size.height)
            .cursor(CursorStyle::Arrow)
            .occlude()
            .children(tentacle_gpui_kit::bench::probe("player.pip-cover"))
            .into_any_element(),
    )
}

//! LE REMPLISSAGE D'UN GESTE PRINCIPAL : le dégradé de la maison, du violet à la couleur du film,
//! par le plus court chemin des TEINTES (`linear-gradient(… in oklch shorter hue)`). GPUI ne mêle ses
//! dégradés qu'en ligne droite : du violet à l'orange, le milieu y serait un gris-brun ; ici il passe
//! par le rose. Peint en quelques tranches jointives, aux coins de la boîte.
use gpui::{Axis, Bounds, Canvas, Pixels, Rgba, canvas, prelude::*};

use super::slices;
use crate::theme;

/// Les tranches : au-delà, l'œil ne voit plus la différence.
const SLICES: usize = 5;

/// Le dégradé, à poser en PREMIER enfant d'une boîte `relative()` : il la remplit, à son rayon.
pub fn action_fill(radius: Pixels) -> Canvas<()> {
    let action = theme::action();
    let stops: [Rgba; SLICES + 1] = std::array::from_fn(|i| action.at(i as f32 / SLICES as f32));
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, _| {
            if action.start == action.end {
                let radius = radius.min(bounds.size.height / 2.0).min(bounds.size.width / 2.0);
                window.paint_quad(gpui::fill(bounds, action.start).corner_radii(radius));
                return;
            }
            slices::paint(bounds, radius, &stops, Axis::Horizontal, window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

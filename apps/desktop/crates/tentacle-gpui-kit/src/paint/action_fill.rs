//! LE REMPLISSAGE D'UN GESTE PRINCIPAL : le dégradé de la maison, du violet à la couleur du film,
//! par le plus court chemin des TEINTES (`linear-gradient(… in oklch shorter hue)`). GPUI ne mêle ses
//! dégradés qu'en ligne droite : du violet à l'orange, le milieu y serait un gris-brun ; ici il passe
//! par le rose. Peint en quelques tranches jointives, aux coins de la boîte.
use gpui::{
    Bounds, Canvas, ContentMask, Pixels, Rgba, canvas, linear_color_stop, linear_gradient, point, prelude::*, px, quad,
    transparent_black,
};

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
            let radius = radius.min(bounds.size.height / 2.0).min(bounds.size.width / 2.0);
            if action.start == action.end {
                window.paint_quad(gpui::fill(bounds, action.start).corner_radii(radius));
                return;
            }
            // Des bords sur des pixels entiers : deux tranches se touchent sans couture.
            let scale = window.scale_factor();
            let cut = |i: usize| {
                let x = bounds.left() + bounds.size.width * (i as f32 / SLICES as f32);
                px((f32::from(x) * scale).round() / scale)
            };
            for (i, pair) in stops.windows(2).enumerate() {
                let slice = Bounds::from_corners(
                    point(if i == 0 { bounds.left() } else { cut(i) }, bounds.top()),
                    point(
                        if i + 1 == SLICES { bounds.right() } else { cut(i + 1) },
                        bounds.bottom(),
                    ),
                );
                let share = |i: usize| i as f32 / SLICES as f32;
                // La boîte ENTIÈRE à chaque fois, vue par une fente : les coins restent ceux de la boîte.
                let fill = linear_gradient(
                    90.0,
                    linear_color_stop(pair[0], share(i)),
                    linear_color_stop(pair[1], share(i + 1)),
                );
                window.with_content_mask(Some(ContentMask { bounds: slice }), |window| {
                    window.paint_quad(quad(
                        bounds,
                        radius,
                        fill,
                        px(0.0),
                        transparent_black(),
                        Default::default(),
                    ));
                });
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

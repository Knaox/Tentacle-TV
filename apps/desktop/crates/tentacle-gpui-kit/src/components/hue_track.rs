//! La piste d'une glissière de TEINTE : le cercle des teintes déroulé (`linear-gradient(90deg in oklch
//! longer hue, …)` de la maquette), à la clarté et à l'intensité où elles se lisent toutes.
use gpui::{
    Bounds, Canvas, ContentMask, Pixels, Rgba, canvas, linear_color_stop, linear_gradient, point, prelude::*, px, quad,
    transparent_black,
};

use crate::theme::oklch::oklch;

const SLICES: usize = 12;

fn hue_at(slice: usize) -> Rgba {
    oklch(0.72, 0.15, slice as f32 / SLICES as f32 * 360.0, 1.0)
}

pub(super) fn hue_track() -> Canvas<()> {
    canvas(
        |_, _, _| (),
        |bounds: Bounds<Pixels>, (), window, _| {
            let scale = window.scale_factor();
            let cut = |i: usize| {
                let x = f32::from(bounds.left() + bounds.size.width * (i as f32 / SLICES as f32));
                px((x * scale).round() / scale)
            };
            for i in 0..SLICES {
                let slice = Bounds::from_corners(point(cut(i), bounds.top()), point(cut(i + 1), bounds.bottom()));
                let share = |i: usize| i as f32 / SLICES as f32;
                let fill = linear_gradient(
                    90.0,
                    linear_color_stop(hue_at(i), share(i)),
                    linear_color_stop(hue_at(i + 1), share(i + 1)),
                );
                window.with_content_mask(Some(ContentMask { bounds: slice }), |window| {
                    window.paint_quad(quad(
                        bounds,
                        bounds.size.height / 2.0,
                        fill,
                        px(0.0),
                        transparent_black(),
                        Default::default(),
                    ));
                });
            }
        },
    )
    .size_full()
}

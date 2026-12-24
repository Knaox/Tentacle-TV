//! L'ANNEAU autour du signe : le temps qui reste se vide dans le sens d'une montre. Une trace pâle le complète.
use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{Bounds, PathBuilder, Pixels, Rgba, Window, canvas, point, prelude::*, px};

const STROKE: f32 = 2.0;

pub(super) fn ring(remaining: f32, ink: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _| {
            arc(window, bounds, 1.0, Rgba { a: ink.a * 0.22, ..ink });
            if remaining > 0.0 {
                arc(window, bounds, remaining, ink);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Un arc depuis le haut, sur `share` de tour.
fn arc(window: &mut Window, bounds: Bounds<Pixels>, share: f32, ink: Rgba) {
    let center = bounds.center();
    let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - STROKE / 2.0;
    let steps = ((share * 72.0).ceil() as usize).max(2);
    let mut path = PathBuilder::stroke(px(STROKE));
    for step in 0..=steps {
        let angle = share * step as f32 / steps as f32 * TAU - FRAC_PI_2;
        let at = point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()));
        if step == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

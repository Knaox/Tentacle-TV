//! L'ANNEAU de la file des transferts (`.ring`) : un lot en file (`bar::queue`, dit par `fiche`), son
//! avancement — un trait de 2,5, la piste, l'arc de la couleur vive depuis le haut, dans le sens
//! horaire. Rien n'anime au repos.
//! Écart : l'arc saute d'une valeur à l'autre (CEF le tourne en `--duration-card`).
use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{Background, Bounds, PathBuilder, Pixels, Window, canvas, point, prelude::*, px};
use tentacle_gpui_kit::theme;

const STROKE: f32 = 2.5;

/// L'anneau, dessiné dans sa boîte `relative()`.
pub fn ring(ratio: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
            let p = theme::palette();
            arc(window, bounds, 0.0, 1.0, p.gauge_track.into());
            if ratio > 0.0 {
                arc(window, bounds, 0.0, ratio, p.accent.into());
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Un arc de `from` à `to` (fractions de tour, 0 en haut), au bord intérieur de la boîte.
fn arc(window: &mut Window, bounds: Bounds<Pixels>, from: f32, to: f32, paint: Background) {
    let center = bounds.center();
    let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - STROKE / 2.0;
    let steps = (((to - from) * 96.0).ceil() as usize).max(2);
    let mut path = PathBuilder::stroke(px(STROKE));
    for step in 0..=steps {
        let turn = from + (to - from) * step as f32 / steps as f32;
        let angle = turn * TAU - FRAC_PI_2;
        let at = point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()));
        if step == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, paint);
    }
}

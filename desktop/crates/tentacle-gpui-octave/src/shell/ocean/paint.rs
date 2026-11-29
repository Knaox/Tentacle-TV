//! Ce que la mer PEINT : une texture étirée dans sa boîte (lueur, reflet), et une bande d'eau — le corps de sa
//! vague rempli d'un dégradé de sa teinte (plein en haut, rien au fond), et la crête de lumière de celle de devant.

use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, IntoElement, PathBuilder, Pixels, RenderImage, Rgba, Window, canvas, linear_color_stop,
    linear_gradient, prelude::*, px,
};

use super::sea::{Band, SPAN, VIEW_HEIGHT, VIEW_WIDTH};
use crate::components::wave::{self, Frame};

/// La texture, étirée sur toute la boîte de son parent.
pub fn stretched(image: Arc<RenderImage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
        },
    )
    .absolute()
    .size_full()
}

/// Une bande : `drift` (unités du dessin) la fait glisser, `amplitude` étire ses crêtes depuis le fond
/// (`scaleY`, origine en bas). `top` : la teinte en haut du corps ; `crest` : le trait de la crête.
pub fn band(band: Band, drift: f32, amplitude: f32, top: Rgba, crest: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                return;
            }
            // 1 800 unités sur 150 % de la scène : la boîte en montre les deux tiers.
            let frame = Frame {
                width: VIEW_WIDTH / SPAN,
                height: VIEW_HEIGHT,
                shift: drift,
                lift: amplitude,
            };
            // `stop-opacity` : la teinte à 15 % du corps, plus rien au fond.
            let fill = linear_gradient(
                180.0,
                linear_color_stop(top, 0.15),
                linear_color_stop(Rgba { a: 0.0, ..top }, 1.0),
            );
            wave::paint_body(window, band.shape(), frame, bounds, fill);
            if band.crest {
                let mut line = PathBuilder::stroke(px(1.25));
                wave::trace(&mut line, band.shape(), frame, bounds);
                if let Ok(line) = line.build() {
                    window.paint_path(line, crest);
                }
            }
        },
    )
    .absolute()
    .size_full()
}

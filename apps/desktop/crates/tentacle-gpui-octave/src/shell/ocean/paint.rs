//! Ce que la mer PEINT : une texture étirée dans sa boîte (lueur, reflet), et une bande d'eau — le corps de sa
//! vague rempli d'un dégradé de sa teinte (plein en haut, rien au fond), et la crête de lumière de celle de devant.

use std::sync::Arc;

use gpui::{
    App, Bounds, ContentMask, Corners, IntoElement, PathBuilder, Pixels, RenderImage, Rgba, Window, canvas,
    linear_color_stop, linear_gradient, point, prelude::*, px, size,
};

use super::sea::{Band, SPAN, VIEW_HEIGHT, VIEW_WIDTH};
use super::texture::FULL;
use crate::components::wave::{self, Frame};

/// La boîte où peindre une texture de `texels` cases de côté (sa case de bord comprise) pour que sa partie utile
/// couvre exactement `bounds` : une case de plus de chaque côté. PUR, testé.
pub fn grown(bounds: Bounds<Pixels>, texels: u32) -> Bounds<Pixels> {
    let inner = texels.saturating_sub(2).max(1) as f32;
    let cell = size(bounds.size.width / inner, bounds.size.height / inner);
    Bounds::new(
        bounds.origin - point(cell.width, cell.height),
        bounds.size + cell + cell,
    )
}

/// La texture (case de bord comprise, `texture::FULL`), étirée sur toute la boîte de son parent et découpée à
/// elle : l'échantillonnage du bord ne lit jamais la tuile voisine de l'atlas (M-20).
pub fn stretched(image: Arc<RenderImage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let painted = grown(bounds, FULL);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                let _ = window.paint_image(painted, painted, Corners::default(), image, 0, false);
            });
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
            wave::paint_body(window, band.shape(), frame, bounds, fill, None);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_partie_utile_de_la_texture_couvre_exactement_la_boite() {
        // 98 cases dont 96 utiles sur 960 × 480 : une case = 10 × 5 points, ajoutée de chaque côté.
        let boite = Bounds::new(point(px(100.0), px(50.0)), size(px(960.0), px(480.0)));
        let peinte = grown(boite, 98);
        assert_eq!(peinte.origin, point(px(90.0), px(45.0)));
        assert_eq!(peinte.size, size(px(980.0), px(490.0)));
    }
}

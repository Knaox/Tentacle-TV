//! Les LUEURS de la scène — `radial-gradient(closest-side, …)` de `oceanMotion.css`, que GPUI ne sait pas
//! peindre : une petite texture calculée UNE fois (la couleur pleine au centre, rien au bord), que la carte
//! graphique étire dans la boîte. Carrée : étirée dans une boîte plus large, elle donne l'ellipse du CSS.

use std::sync::Arc;

use gpui::{RenderImage, Rgba};
use tentacle_gpui_kit::images::render_image_from_bgra;

/// Le côté de la texture : assez pour un dégradé sans palier une fois étiré sur un millier de points.
const SIDE: u32 = 96;

/// Les pixels BGRA droits d'un dégradé radial : `color` à l'alpha `alpha` au centre, transparent au bord.
fn pixels(color: Rgba, alpha: f32) -> Vec<u8> {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (blue, green, red) = (channel(color.b), channel(color.g), channel(color.r));
    let half = SIDE as f32 / 2.0;
    let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (dx, dy) = ((x as f32 + 0.5 - half) / half, (y as f32 + 0.5 - half) / half);
            let fall = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            out.extend([blue, green, red, channel(alpha * fall)]);
        }
    }
    out
}

/// La texture d'une lueur ; à rendre par `App::drop_image` quand elle ne sert plus.
pub fn radial(color: Rgba, alpha: f32) -> Option<Arc<RenderImage>> {
    render_image_from_bgra(SIDE, SIDE, pixels(color, alpha))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lueur_est_pleine_au_centre_et_nulle_au_bord() {
        let rose = Rgba {
            r: 1.0,
            g: 0.5,
            b: 0.0,
            a: 1.0,
        };
        let texture = pixels(rose, 0.2);
        assert_eq!(texture.len(), (SIDE * SIDE * 4) as usize);
        let at = |x: u32, y: u32| {
            let start = ((y * SIDE + x) * 4) as usize;
            [
                texture[start],
                texture[start + 1],
                texture[start + 2],
                texture[start + 3],
            ]
        };
        // BGRA : le bleu d'abord ; au centre, presque tout l'alpha demandé (0,2 × 255 = 51).
        let centre = at(SIDE / 2, SIDE / 2);
        assert_eq!((centre[0], centre[1], centre[2]), (0, 128, 255));
        assert!(centre[3] >= 49 && centre[3] <= 51, "{}", centre[3]);
        assert_eq!(at(0, 0)[3], 0, "rien dans les coins");
        assert!(at(SIDE / 2, 1)[3] <= 2, "presque rien au bord");
        assert!(at(SIDE / 2, SIDE / 4)[3] > 20, "la moitié à mi-chemin");
    }
}

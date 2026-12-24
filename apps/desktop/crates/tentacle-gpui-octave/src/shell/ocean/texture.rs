//! Les LUEURS de la scène — `radial-gradient(closest-side, …)` de `oceanMotion.css`, que GPUI ne sait pas
//! peindre : une petite texture calculée UNE fois (la couleur pleine au centre, rien au bord), que la carte
//! graphique étire dans la boîte. Carrée : étirée dans une boîte plus large, elle donne l'ellipse du CSS.
//!
//! M-20 (vague 4M) : l'atlas de GPUI range ses tuiles SANS marge ; étirée d'un facteur 13, la lueur lisait au
//! filtrage bilinéaire de son bord la tuile voisine (une pochette, un glyphe) — des traits clairs en travers du
//! plein écran, aux bords des boîtes des reflets et de la lueur. La texture porte donc une case de BORD tout
//! autour (qui répète sa voisine) : `paint::stretched` la peint une case plus grande et la découpe à sa boîte,
//! comme le halo des extensions et le voile des fiches.

use std::sync::Arc;

use gpui::{RenderImage, Rgba};
use tentacle_gpui_kit::images::render_image_from_bgra;

/// Le côté de la texture : assez pour un dégradé sans palier une fois étiré sur un millier de points.
const SIDE: u32 = 96;

/// Le côté de la texture livrée : la case de bord de chaque côté comprise.
pub const FULL: u32 = SIDE + 2;

/// Les pixels BGRA droits d'un dégradé radial : `color` à l'alpha `alpha` au centre, transparent au bord ; une
/// case de bord tout autour répète la case voisine.
fn pixels(color: Rgba, alpha: f32) -> Vec<u8> {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (blue, green, red) = (channel(color.b), channel(color.g), channel(color.r));
    let half = SIDE as f32 / 2.0;
    let mut out = Vec::with_capacity((FULL * FULL * 4) as usize);
    for row in 0..FULL {
        for column in 0..FULL {
            let (x, y) = (column.clamp(1, SIDE) - 1, row.clamp(1, SIDE) - 1);
            let (dx, dy) = ((x as f32 + 0.5 - half) / half, (y as f32 + 0.5 - half) / half);
            let fall = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            out.extend([blue, green, red, channel(alpha * fall)]);
        }
    }
    out
}

/// La texture d'une lueur ; à rendre par `App::drop_image` quand elle ne sert plus.
pub fn radial(color: Rgba, alpha: f32) -> Option<Arc<RenderImage>> {
    render_image_from_bgra(FULL, FULL, pixels(color, alpha))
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
        assert_eq!(texture.len(), (FULL * FULL * 4) as usize);
        // Les coordonnées de la lueur elle-même (la case de bord décale tout d'une case).
        let at = |x: u32, y: u32| {
            let start = (((y + 1) * FULL + x + 1) * 4) as usize;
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

    #[test]
    fn la_case_de_bord_repete_sa_voisine_et_reste_presque_transparente() {
        let blanc = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        };
        let texture = pixels(blanc, 0.45);
        let alpha = |column: u32, row: u32| texture[((row * FULL + column) * 4 + 3) as usize];
        for i in 0..FULL {
            // Les quatre bords : presque rien (la lueur s'éteint au bord de sa boîte).
            for (column, row) in [(i, 0), (i, FULL - 1), (0, i), (FULL - 1, i)] {
                assert!(alpha(column, row) <= 2, "bord ({column}, {row})");
            }
            // Et chaque case de bord vaut sa voisine de l'intérieur.
            assert_eq!(alpha(i, 0), alpha(i, 1));
            assert_eq!(alpha(0, i), alpha(1, i));
        }
    }
}

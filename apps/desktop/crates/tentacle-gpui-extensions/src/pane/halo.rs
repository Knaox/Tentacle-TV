//! Le HALO de marque en tête d'une page d'extension. La référence (`HubHeader.tsx`) pose, sous son
//! en-tête, un calque `absolute inset-x-0 top-0 h-56` peint
//! `radial-gradient(60% 100% at 20% 0%, rgba(var(--brand-rgb), .22), transparent 70%)`.
//!
//! GPUI n'a pas de dégradé radial : la formule est CALCULÉE une fois par thème dans une texture
//! basse définition (le dégradé est lisse : étirée par la carte graphique, elle est la même à l'œil)
//! — 12 Ko, gardée tant que l'app vit. Elle s'étire sur la largeur de la page comme le calque de la
//! référence (l'ellipse suit la boîte).
use std::cell::RefCell;
use std::sync::Arc;

use gpui::{Bounds, Corners, Div, Pixels, RenderImage, canvas, div, prelude::*, px};
use tentacle_gpui_kit::images::render_image_from_bgra;
use tentacle_gpui_kit::theme::{self, ThemeMode};

/// La hauteur du calque (`h-56`).
pub const HEIGHT: f32 = 224.0;
/// La texture : une case pour 15 × 7 points d'une page de 1440.
const COLUMNS: u32 = 96;
const ROWS: u32 = 32;
/// L'opacité au centre, et `--brand-rgb` (sombre, clair).
const ALPHA: f32 = 0.22;
const BRAND: ([u8; 3], [u8; 3]) = ([139, 92, 246], [124, 58, 237]);

thread_local! {
    static TEXTURE: RefCell<Option<(bool, Arc<RenderImage>)>> = const { RefCell::new(None) };
}

/// L'opacité du halo au point (`u`, `v`) de sa boîte, en parts de sa largeur et de sa hauteur :
/// une ellipse de rayons 60 % × 100 % centrée en (20 %, 0), pleine au centre, nulle à 70 % du
/// rayon (interpolation linéaire des arrêts du CSS). PUR, testé.
pub fn alpha_at(u: f32, v: f32) -> f32 {
    let (dx, dy) = ((u - 0.2) / 0.6, v);
    let distance = (dx * dx + dy * dy).sqrt();
    ALPHA * (1.0 - distance / 0.7).max(0.0)
}

/// Les pixels BGRA droits de la texture, avec une case de BORD tout autour qui répète la case
/// voisine : la carte graphique RÉPÈTE la texture à ses bords (le bas reprenait le haut — un trait
/// violet sous le halo) ; peinte une case plus grande de chaque côté et découpée à sa boîte, elle
/// s'échantillonne comme une texture bornée.
fn pixels(rgb: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::with_capacity(((COLUMNS + 2) * (ROWS + 2) * 4) as usize);
    for row in 0..ROWS + 2 {
        for column in 0..COLUMNS + 2 {
            let u = (column.clamp(1, COLUMNS) as f32 - 0.5) / COLUMNS as f32;
            let v = (row.clamp(1, ROWS) as f32 - 0.5) / ROWS as f32;
            let alpha = (alpha_at(u, v) * 255.0).round() as u8;
            out.extend_from_slice(&[rgb[2], rgb[1], rgb[0], alpha]);
        }
    }
    out
}

fn texture() -> Option<Arc<RenderImage>> {
    let dark = theme::mode() == ThemeMode::Dark;
    TEXTURE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some((for_dark, image)) = slot.as_ref()
            && *for_dark == dark
        {
            return Some(image.clone());
        }
        let rgb = if dark { BRAND.0 } else { BRAND.1 };
        let image = render_image_from_bgra(COLUMNS + 2, ROWS + 2, pixels(rgb))?;
        *slot = Some((dark, image.clone()));
        Some(image)
    })
}

/// Le calque du halo, à poser en tête du contenu d'une page (parent relatif).
pub fn layer() -> Div {
    let image = texture();
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(HEIGHT))
        .overflow_hidden()
        .children(image.map(|image| {
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, (), window, _| {
                    // Une case de bord de chaque côté, hors de la boîte (découpée).
                    let cell = gpui::size(bounds.size.width / COLUMNS as f32, bounds.size.height / ROWS as f32);
                    let grown = Bounds::new(
                        bounds.origin - gpui::point(cell.width, cell.height),
                        bounds.size + cell + cell,
                    );
                    let _ = window.paint_image(grown, grown, Corners::default(), image, 0, false);
                },
            )
            .size_full()
        }))
}

#[cfg(test)]
mod tests {
    use super::alpha_at;

    #[test]
    fn le_halo_suit_la_formule_de_la_reference() {
        // Plein au centre (20 %, haut), nul à 70 % du rayon et au-delà.
        assert!((alpha_at(0.2, 0.0) - 0.22).abs() < 1e-6);
        assert_eq!(alpha_at(0.2 + 0.6 * 0.7, 0.0), 0.0);
        assert_eq!(alpha_at(0.2, 0.7), 0.0);
        assert_eq!(alpha_at(1.0, 1.0), 0.0);
        // À mi-chemin du bord transparent : la moitié.
        assert!((alpha_at(0.2, 0.35) - 0.11).abs() < 1e-6);
    }
}

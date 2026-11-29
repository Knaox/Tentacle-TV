//! LA LUEUR DE RACCORD d'une scène — `HeroAmbilight` / `AmbilightLayer.tsx`, `.hero-glow` : le décor
//! réduit (128 de large), flouté (48 px), saturé (× 1,7), plafonné en lumière (× 0,4), fondu en
//! `screen` à 50 % sous un masque vertical (rien avant 48 %, plein de 74 à 92 %, rien à 100 %). C'est
//! elle qui teinte la page sous la scène.
//!
//! GPUI n'a ni flou, ni filtre, ni fusion : la lueur est CALCULÉE une fois (l'image source est
//! minuscule) en une texture basse définition, étirée par la carte graphique. La fusion `screen` sur
//! la page sombre (`d + s·(1 − d)`, `d` ≈ 0,04) se rend par une couleur `s / a` à l'alpha
//! `a = max(s)` : l'écart est de `d·(a − s)`, sous le niveau. Son zoom d'entrée (1 → 1,12 en 8 s)
//! n'est pas joué : la lueur est rendue à son échelle d'arrivée.
use std::sync::Arc;

use crate::images::render_image_from_bgra;
use gpui::{App, RenderImage, Window};

/// Un texel pour autant de points (le flou vaut trois fois plus).
pub const CELL: f32 = 16.0;
/// `--hero-ambilight-blur`, `--hero-ambilight-sat`, `--hero-ambilight-brightness` (`.hero-glow`),
/// `--detail-ambilight-opacity`, l'échelle d'arrivée de `hero-halo-zoom`.
const BLUR: f32 = 48.0;
const SATURATION: f32 = 1.7;
const BRIGHTNESS: f32 = 0.4;
const OPACITY: f32 = 0.5;
const ZOOM: f32 = 1.12;

/// Le masque de `.hero-glow` : `transparent 48%, #000 74%, #000 92%, transparent 100%`.
fn mask(part: f32) -> f32 {
    if part <= 0.48 || part >= 1.0 {
        0.0
    } else if part < 0.74 {
        (part - 0.48) / 0.26
    } else if part <= 0.92 {
        1.0
    } else {
        (1.0 - part) / 0.08
    }
}

/// `saturate(s)` du CSS, sur des composantes sRGB.
fn saturate(rgb: [f32; 3], s: f32) -> [f32; 3] {
    let [r, g, b] = rgb;
    [
        (0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b,
    ]
}

/// Un flou gaussien séparable d'écart type `sigma` (en pixels de la source), bords répétés.
fn blur(source: &[[f32; 3]], width: usize, height: usize, sigma: f32) -> Vec<[f32; 3]> {
    if sigma <= 0.01 || width == 0 || height == 0 {
        return source.to_vec();
    }
    let radius = (sigma * 3.0).ceil() as isize;
    let kernel: Vec<f32> = (-radius..=radius)
        .map(|offset| (-(offset * offset) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f32 = kernel.iter().sum();
    let pass = |input: &[[f32; 3]], horizontal: bool| -> Vec<[f32; 3]> {
        let mut out = vec![[0.0f32; 3]; input.len()];
        for y in 0..height as isize {
            for x in 0..width as isize {
                let mut acc = [0.0f32; 3];
                for (index, weight) in kernel.iter().enumerate() {
                    let offset = index as isize - radius;
                    let (sx, sy) = if horizontal {
                        ((x + offset).clamp(0, width as isize - 1), y)
                    } else {
                        (x, (y + offset).clamp(0, height as isize - 1))
                    };
                    let texel = input[sy as usize * width + sx as usize];
                    for channel in 0..3 {
                        acc[channel] += texel[channel] * weight;
                    }
                }
                out[y as usize * width + x as usize] = acc.map(|value| value / total);
            }
        }
        out
    };
    pass(&pass(source, true), false)
}

/// La source en un point (coordonnées de pixel, bilinéaire, bords répétés).
fn bilinear(source: &[[f32; 3]], width: usize, height: usize, x: f32, y: f32) -> [f32; 3] {
    let (fx, fy) = (
        (x - 0.5).clamp(0.0, width as f32 - 1.0),
        (y - 0.5).clamp(0.0, height as f32 - 1.0),
    );
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let at = |x: usize, y: usize| source[y * width + x];
    let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    [0, 1, 2].map(|i| (a[i] * (1.0 - tx) + b[i] * tx) * (1.0 - ty) + (c[i] * (1.0 - tx) + d[i] * tx) * ty)
}

/// La texture de la lueur pour une boîte de `box_width` × `box_height` points : BGRA droit, sur une
/// grille de `CELL` points qui déborde d'un texel de chaque côté. Rend (pixels, colonnes, rangées).
pub fn rasterize(
    source_bgra: &[u8],
    width: usize,
    height: usize,
    box_width: f32,
    box_height: f32,
) -> (Vec<u8>, u32, u32) {
    let columns = (box_width / CELL).ceil() as u32 + 2;
    let rows = (box_height / CELL).ceil() as u32 + 2;
    if width == 0 || height == 0 || source_bgra.len() < width * height * 4 {
        return (vec![0; (columns * rows * 4) as usize], columns, rows);
    }
    let source: Vec<[f32; 3]> = source_bgra
        .as_chunks::<4>()
        .0
        .iter()
        .take(width * height)
        .map(|texel| {
            [
                f32::from(texel[2]) / 255.0,
                f32::from(texel[1]) / 255.0,
                f32::from(texel[0]) / 255.0,
            ]
        })
        .collect();
    // `object-cover` dans la boîte, puis le zoom d'arrivée, autour du centre.
    let cover = (box_width / width as f32).max(box_height / height as f32);
    let scale = cover * ZOOM;
    let blurred = blur(&source, width, height, BLUR / cover);
    let mut out = Vec::with_capacity((columns * rows * 4) as usize);
    for row in 0..rows {
        let y = (row as f32 - 0.5) * CELL;
        let veil = mask(y / box_height) * BRIGHTNESS * OPACITY;
        for column in 0..columns {
            let x = (column as f32 - 0.5) * CELL;
            let sx = (x - box_width / 2.0) / scale + width as f32 / 2.0;
            let sy = (y - box_height / 2.0) / scale + height as f32 / 2.0;
            let rgb = saturate(bilinear(&blurred, width, height, sx, sy), SATURATION)
                .map(|value| value.clamp(0.0, 1.0) * veil);
            let alpha = rgb[0].max(rgb[1]).max(rgb[2]);
            let straight = |value: f32| if alpha > 0.0 { value / alpha } else { 0.0 };
            let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
            out.extend_from_slice(&[
                byte(straight(rgb[2])),
                byte(straight(rgb[1])),
                byte(straight(rgb[0])),
                byte(alpha),
            ]);
        }
    }
    (out, columns, rows)
}

/// La lueur en cours d'une vue : refaite quand la boîte ou la source changent.
#[derive(Default)]
pub struct GlowCache {
    current: Option<((u32, u32, usize), Arc<RenderImage>)>,
}

impl GlowCache {
    pub fn get(
        &mut self,
        source: &Arc<RenderImage>,
        box_width: f32,
        box_height: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let key = (
            box_width.round() as u32,
            box_height.round() as u32,
            Arc::as_ptr(source) as usize,
        );
        if let Some((known, image)) = &self.current
            && *known == key
        {
            return Some(image.clone());
        }
        let size = source.size(0);
        let (pixels, columns, rows) = rasterize(
            source.as_bytes(0)?,
            size.width.0 as usize,
            size.height.0 as usize,
            box_width,
            box_height,
        );
        let image = render_image_from_bgra(columns, rows, pixels)?;
        if let Some((_, old)) = self.current.replace((key, image.clone())) {
            cx.drop_image(old, Some(window));
        }
        Some(image)
    }

    /// La vue s'en va : sa tuile aussi.
    pub fn release(&mut self, cx: &mut App) {
        if let Some((_, old)) = self.current.take() {
            cx.drop_image(old, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_masque_de_la_lueur() {
        assert_eq!(mask(0.3), 0.0);
        assert!((mask(0.61) - 0.5).abs() < 1e-5);
        assert_eq!(mask(0.8), 1.0);
        assert!((mask(0.96) - 0.5).abs() < 1e-5);
        assert_eq!(mask(1.0), 0.0);
    }

    #[test]
    fn un_gris_reste_gris_et_un_aplat_reste_plat() {
        // `saturate` ne touche pas un gris ; le flou ne change pas un aplat.
        let gray = saturate([0.5, 0.5, 0.5], SATURATION);
        assert!(gray.iter().all(|value| (value - 0.5).abs() < 1e-3));
        let flat = vec![[0.2, 0.4, 0.6]; 12];
        assert!(blur(&flat, 4, 3, 2.0).iter().all(|texel| (texel[1] - 0.4).abs() < 1e-5));
    }

    #[test]
    fn la_lueur_d_un_rouge_plein() {
        // Source rouge 2 × 2 dans une boîte 320 × 1000 : au plein du masque (80 %), le rouge saturé
        // (1,0) × 0,4 × 0,5 = 0,2 → alpha 51, couleur rouge pur ; en haut, rien.
        let source = [0u8, 0, 255, 255].repeat(4);
        let (pixels, columns, rows) = rasterize(&source, 2, 2, 320.0, 1000.0);
        assert_eq!((columns, rows), (22, 65));
        let at = |row: u32, column: u32| {
            let i = ((row * columns + column) * 4) as usize;
            [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
        };
        assert_eq!(at(2, 10)[3], 0);
        // Rangée 51 : y = 808 → 80,8 % de la boîte.
        assert_eq!(at(51, 10), [0, 0, 255, 51]);
    }
}

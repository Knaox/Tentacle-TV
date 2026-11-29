//! Le fond d'ambiance — les DEUX teintes d'une image (affiche, décor, pochette), PURES :
//! `ambientTint.ts` et `capTintLuminance` (`paneMaterial.ts`) de la référence. La moitié gauche et la
//! moitié droite, chacune une moyenne pondérée par la saturation (une affiche noire et rouge donne
//! du rouge, pas du gris), ravivée si elle est terne, puis ramenée sous la luminance de nos roses —
//! une affiche jaune ou blanche ne fait jamais tomber le texte d'un verre sous l'AA. Une moitié
//! sans couleur prend la teinte de l'autre ; une image sans couleur n'a pas de teinte.
use std::sync::Arc;

use gpui::RenderImage;

/// Sous ce poids (pixels presque gris), pas de teinte.
const MIN_WEIGHT: f32 = 0.02;
/// Une teinte trop terne est ravivée jusque-là (saturation HSV).
const MIN_SATURATION: f32 = 0.45;
/// `AMBIENT_TINT_MAX_LUMINANCE` : la luminance relative au plus d'une teinte.
const MAX_LUMINANCE: f32 = 0.2;
/// La vignette lue (`useImageTint` : 24 × 16).
const SAMPLE: (usize, usize) = (24, 16);

fn weighted_tint(rgba: &[[u8; 4]], width: usize, from_x: usize, to_x: usize) -> Option<[f32; 3]> {
    let (mut sum, mut total, mut count) = ([0.0f32; 3], 0.0f32, 0usize);
    for row in rgba.chunks(width) {
        for texel in &row[from_x.min(row.len())..to_x.min(row.len())] {
            if texel[3] < 200 {
                continue;
            }
            count += 1;
            let [r, g, b] = [f32::from(texel[0]), f32::from(texel[1]), f32::from(texel[2])];
            let max = r.max(g).max(b);
            if max < 20.0 {
                continue;
            }
            let saturation = (max - r.min(g).min(b)) / max;
            let weight = saturation * saturation;
            sum = [sum[0] + r * weight, sum[1] + g * weight, sum[2] + b * weight];
            total += weight;
        }
    }
    if count == 0 || total / (count as f32) < MIN_WEIGHT {
        return None;
    }
    Some(vivid(sum.map(|channel| channel / total)))
}

/// Ravive une teinte terne (même teinte, la saturation portée à `MIN_SATURATION`).
fn vivid(color: [f32; 3]) -> [f32; 3] {
    let max = color[0].max(color[1]).max(color[2]);
    let min = color[0].min(color[1]).min(color[2]);
    if max == 0.0 || (max - min) / max >= MIN_SATURATION {
        return color;
    }
    let floor = max * (1.0 - MIN_SATURATION);
    let scale = if max == min { 0.0 } else { (max - floor) / (max - min) };
    color.map(|value| max - (max - value) * scale)
}

/// La luminance relative (WCAG) d'une couleur sRGB 0 → 255.
fn luminance(color: [f32; 3]) -> f32 {
    let channel = |value: f32| {
        let s = value / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color[0]) + 0.7152 * channel(color[1]) + 0.0722 * channel(color[2])
}

/// Une teinte ramenée sous la luminance de nos roses (même teinte, plus sombre).
fn capped(color: [f32; 3]) -> [u8; 3] {
    let round = |color: [f32; 3]| color.map(|value| value.round().clamp(0.0, 255.0) as u8);
    if luminance(color) <= MAX_LUMINANCE {
        return round(color);
    }
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..16 {
        let k = (low + high) / 2.0;
        if luminance(color.map(|value| value * k)) > MAX_LUMINANCE {
            high = k;
        } else {
            low = k;
        }
    }
    round(color.map(|value| value * low))
}

/// Les deux teintes de pixels RGBA `width` de large (une vignette réduite), gauche puis droite —
/// ou rien si l'image n'a pas de couleur.
pub fn tints_from_pixels(rgba: &[[u8; 4]], width: usize) -> Option<[[u8; 3]; 2]> {
    if width == 0 || rgba.is_empty() {
        return None;
    }
    let half = (width / 2).max(1);
    let left = weighted_tint(rgba, width, 0, half);
    let right = weighted_tint(rgba, width, half, width);
    Some([capped(left.or(right)?), capped(right.or(left)?)])
}

/// Les deux teintes d'une image DÉCODÉE (BGRA, celle du cache des images) : réduite à 24 × 16 par
/// moyenne de ses cases, comme le canevas de la référence.
pub fn tints_of(image: &Arc<RenderImage>) -> Option<[[u8; 3]; 2]> {
    let size = image.size(0);
    let (width, height) = (size.width.0 as usize, size.height.0 as usize);
    let bgra = image.as_bytes(0)?;
    if width == 0 || height == 0 || bgra.len() < width * height * 4 {
        return None;
    }
    let (columns, rows) = (SAMPLE.0.min(width), SAMPLE.1.min(height));
    let mut sample = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        let (y0, y1) = (
            row * height / rows,
            ((row + 1) * height / rows).max(row * height / rows + 1),
        );
        for column in 0..columns {
            let (x0, x1) = (
                column * width / columns,
                ((column + 1) * width / columns).max(column * width / columns + 1),
            );
            let (mut sum, mut count) = ([0u32; 4], 0u32);
            for y in y0..y1.min(height) {
                for x in x0..x1.min(width) {
                    let at = (y * width + x) * 4;
                    // BGRA → RGBA.
                    sum[0] += u32::from(bgra[at + 2]);
                    sum[1] += u32::from(bgra[at + 1]);
                    sum[2] += u32::from(bgra[at]);
                    sum[3] += u32::from(bgra[at + 3]);
                    count += 1;
                }
            }
            sample.push(sum.map(|total| (total / count.max(1)) as u8));
        }
    }
    tints_from_pixels(&sample, columns)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image `w × h` : la moitié gauche `left`, la droite `right` (les essais de `ambientTint.test.ts`).
    fn image(w: usize, h: usize, left: [u8; 3], right: [u8; 3]) -> Vec<[u8; 4]> {
        (0..w * h)
            .map(|at| {
                let [r, g, b] = if at % w < w / 2 { left } else { right };
                [r, g, b, 255]
            })
            .collect()
    }

    #[test]
    fn left_then_right_each_of_its_colour() {
        let [left, right] = tints_from_pixels(&image(8, 4, [200, 20, 60], [30, 60, 200]), 8).expect("teintes");
        assert!(left[0] > left[2]);
        assert!(right[2] > right[0]);
    }

    #[test]
    fn a_yellow_or_white_poster_is_brought_under_our_pinks() {
        let tints = tints_from_pixels(&image(8, 4, [255, 230, 0], [255, 240, 60]), 8).expect("teintes");
        for tint in tints {
            assert!(luminance(tint.map(f32::from)) <= MAX_LUMINANCE + 0.002, "{tint:?}");
        }
    }

    #[test]
    fn a_grey_half_takes_the_other_and_a_grey_image_has_no_tint() {
        let [left, right] = tints_from_pixels(&image(8, 4, [128, 128, 128], [20, 140, 90]), 8).expect("teintes");
        assert_eq!(left, right);
        assert_eq!(tints_from_pixels(&image(8, 4, [90, 90, 90], [200, 200, 200]), 8), None);
    }

    #[test]
    fn a_transparent_image_has_no_tint() {
        assert_eq!(tints_from_pixels(&[[0, 0, 0, 0]; 32], 8), None);
    }
}

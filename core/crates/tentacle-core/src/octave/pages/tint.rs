//! La TEINTE d'une pochette — `motion/artworkTint.ts` : le lavis en tête d'une vue (`CollectionHeader`)
//! et l'eau du lecteur plein écran. Une moyenne PONDÉRÉE par la saturation (une pochette noire et rouge
//! donne du rouge, pas du gris), ramenée dans une plage sûre — jamais trop sombre pour se voir sur l'encre,
//! jamais criarde. Une pochette sans couleur (noir et blanc) n'a pas de teinte : la vue garde son encre.
//!
//! Les pixels viennent de la plateforme (une vignette réduite à 24 × 24, RGBA) ; la règle est ici.

/// Sous ce poids moyen (pixels presque gris), pas de teinte.
const MIN_WEIGHT: f64 = 0.02;
const TARGET_LIGHTNESS: f64 = 0.62;
const MIN_SATURATION: f64 = 0.45;
const MAX_SATURATION: f64 = 0.85;

fn rgb_to_hsl(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn hue_to_rgb(p: f64, q: f64, t: f64) -> f64 {
    let u = if t < 0.0 {
        t + 1.0
    } else if t > 1.0 {
        t - 1.0
    } else {
        t
    };
    if u < 1.0 / 6.0 {
        p + (q - p) * 6.0 * u
    } else if u < 0.5 {
        q
    } else if u < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - u) * 6.0
    } else {
        p
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> [u8; 3] {
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    // `Math.round` de JavaScript : la moitié monte (les canaux sont positifs).
    let channel = |t: f64| (hue_to_rgb(p, q, t) * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8;
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

/// La teinte de pixels RGBA (une vignette réduite), ou `None` si la pochette n'a pas de couleur.
pub fn tint_from_pixels(data: &[u8]) -> Option<[u8; 3]> {
    let (mut r, mut g, mut b, mut total) = (0.0, 0.0, 0.0, 0.0);
    let mut count = 0_usize;
    let (pixels, _) = data.as_chunks::<4>();
    for pixel in pixels {
        if pixel[3] < 200 {
            continue;
        }
        count += 1;
        let (pr, pg, pb) = (
            f64::from(pixel[0]) / 255.0,
            f64::from(pixel[1]) / 255.0,
            f64::from(pixel[2]) / 255.0,
        );
        let max = pr.max(pg).max(pb);
        let min = pr.min(pg).min(pb);
        if max < 0.08 {
            continue;
        }
        let saturation = (max - min) / max;
        // La couleur compte au carré de sa saturation : quelques pixels vifs l'emportent sur un fond terne.
        let weight = saturation * saturation;
        r += pr * weight;
        g += pg * weight;
        b += pb * weight;
        total += weight;
    }
    if count == 0 || total / (count as f64) < MIN_WEIGHT {
        return None;
    }
    let (h, s, _) = rgb_to_hsl(r / total, g / total, b / total);
    Some(hsl_to_rgb(h, s.clamp(MIN_SATURATION, MAX_SATURATION), TARGET_LIGHTNESS))
}

/// La teinte en triplet CSS (« 236, 72, 153 »), la forme de `--oc-hero-tint-rgb`.
pub fn rgb_triplet([r, g, b]: [u8; 3]) -> String {
    format!("{r}, {g}, {b}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(pixel: [u8; 4], count: usize) -> Vec<u8> {
        pixel.repeat(count)
    }

    #[test]
    fn a_red_cover_gives_a_bright_safe_red() {
        // Rouge pur : saturation ramenée à 0,85, clarté 0,62 — hsl(0, 85 %, 62 %).
        assert_eq!(tint_from_pixels(&filled([255, 0, 0, 255], 576)), Some([240, 76, 76]));
    }

    #[test]
    fn black_and_white_has_no_tint() {
        let mut data = filled([0, 0, 0, 255], 288);
        data.extend(filled([255, 255, 255, 255], 288));
        assert_eq!(tint_from_pixels(&data), None);
        assert_eq!(tint_from_pixels(&[]), None);
        // Transparent : rien ne compte.
        assert_eq!(tint_from_pixels(&filled([255, 0, 0, 10], 16)), None);
    }

    #[test]
    fn a_few_vivid_pixels_outweigh_a_dull_ground() {
        // Un fond gris et un quart de vert vif : la teinte est verte, pas grise.
        let mut data = filled([120, 120, 120, 255], 432);
        data.extend(filled([0, 200, 0, 255], 144));
        let [r, g, b] = tint_from_pixels(&data).expect("une teinte");
        assert!(g > r && g > b, "{r}, {g}, {b}");
        assert_eq!(rgb_triplet([r, g, b]), format!("{r}, {g}, {b}"));
    }

    #[test]
    fn a_pale_tint_is_lifted_to_the_minimum_saturation() {
        // Un bleu terne mais présent partout : saturation relevée à 0,45.
        let [r, g, b] = tint_from_pixels(&filled([90, 100, 140, 255], 576)).expect("une teinte");
        let (_, s, l) = rgb_to_hsl(f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
        assert!((s - 0.45).abs() < 0.02 && (l - 0.62).abs() < 0.01, "{s} {l}");
    }
}

//! La PREUVE de lisibilité d'une surface de verre (I-8) — le modèle de `surfaceMaterial.ts` de la
//! référence : le dessous traverse le givre (saturation 0,75), la teinte du ton se pose dessus, le
//! reflet du haut par-dessus, puis le texte. Le pire contraste sur 216 dessous (le cube RGB par pas
//! de 51 : blanc, noir, primaires saturées) doit tenir l'AA (4,5:1) pour chaque encre de la surface.
//! Le verre natif d'AppKit n'est pas ce modèle (il éclaircit davantage, fenêtre active) : le banc
//! le mesure sur les captures (`vague4i/verre/RAPPORT.md`) ; ce modèle tient les JETONS.
use gpui::Rgba;

/// L'AA de WCAG pour un texte courant.
pub const WCAG_AA_TEXT: f32 = 4.5;

fn linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// La luminance relative (WCAG) d'une couleur opaque.
pub fn luminance(color: Rgba) -> f32 {
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// Le contraste WCAG de deux couleurs opaques.
pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `top` posé sur `below` (opaque) : le résultat, opaque.
pub fn over(top: Rgba, below: Rgba) -> Rgba {
    let mix = |t: f32, b: f32| t * top.a + b * (1.0 - top.a);
    Rgba {
        r: mix(top.r, below.r),
        g: mix(top.g, below.g),
        b: mix(top.b, below.b),
        a: 1.0,
    }
}

/// `saturate(s)` de CSS (Filter Effects).
fn saturate(c: Rgba, s: f32) -> Rgba {
    let clamp = |v: f32| v.clamp(0.0, 1.0);
    Rgba {
        r: clamp((0.213 + 0.787 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 - 0.072 * s) * c.b),
        g: clamp((0.213 - 0.213 * s) * c.r + (0.715 + 0.285 * s) * c.g + (0.072 - 0.072 * s) * c.b),
        b: clamp((0.213 - 0.213 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 + 0.928 * s) * c.b),
        a: 1.0,
    }
}

/// La surface du ton `dark`, de teinte `fill`, posée sur `backdrop`, au reflet `sheen_at` (0 ou 1).
pub fn surface_over(backdrop: Rgba, fill: Rgba, dark: bool, sheen_at: f32) -> Rgba {
    let sheen = Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: if dark { 0.05 } else { 0.3 } * sheen_at,
    };
    over(sheen, over(fill, saturate(backdrop, 0.75)))
}

/// Le PIRE contraste du texte `text` sur la surface (teinte `fill`, ton `dark`), sur tout le cube.
pub fn worst_contrast(text: Rgba, fill: Rgba, dark: bool) -> f32 {
    let mut worst = f32::INFINITY;
    let steps = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
    for r in steps {
        for g in steps {
            for b in steps {
                for sheen_at in [0.0, 1.0] {
                    let surface = surface_over(Rgba { r, g, b, a: 1.0 }, fill, dark, sheen_at);
                    worst = worst.min(contrast(over(text, surface), surface));
                }
            }
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::ink::{surface_inks, surface_material};

    /// I-8 : chaque encre d'une surface (principale, secondaire, danger) tient l'AA sur tout dessous,
    /// dans les DEUX tons — la plateforme non cochée d'un menu (encre secondaire) comprise.
    #[test]
    fn encres_des_surfaces_lisibles_sur_tout_dessous() {
        for dark in [true, false] {
            let (_, fill) = surface_material(dark);
            let (primary, secondary, danger) = surface_inks(dark);
            for (name, ink) in [("principale", primary), ("secondaire", secondary), ("danger", danger)] {
                let worst = worst_contrast(ink, fill, dark);
                assert!(worst >= WCAG_AA_TEXT, "ton sombre={dark} encre {name} : {worst:.2}:1");
            }
        }
    }

    /// L'ancienne encre secondaire des surfaces (celle des CONTRÔLES, 0,62 sur un verre clair) ne
    /// tenait pas l'AA : la raison d'I-8, chiffrée.
    #[test]
    fn l_encre_des_controles_ne_suffisait_pas() {
        let (_, fill) = surface_material(false);
        let old = Rgba {
            r: 12.0 / 255.0,
            g: 12.0 / 255.0,
            b: 18.0 / 255.0,
            a: 0.62,
        };
        assert!(worst_contrast(old, fill, false) < WCAG_AA_TEXT);
    }

    #[test]
    fn contraste_wcag_du_blanc_sur_noir() {
        let white = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        };
        let black = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        assert!((contrast(white, black) - 21.0).abs() < 0.01);
    }
}

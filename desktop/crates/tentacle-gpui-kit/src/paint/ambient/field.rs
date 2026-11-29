//! Le fond d'ambiance, sa part PURE : les cinq taches, la couleur en un point, la texture.
use gpui::Rgba;

use crate::theme::{self, ThemeMode};

/// La grille de la texture : assez fine pour que le tramage ne se lise pas une fois étirée.
pub(super) const COLUMNS: u32 = 720;
pub(super) const ROWS: u32 = 450;
/// L'encre de la maquette sous le verre, en sombre (`--surface-0: #07050c` de `paneShell.css`).
const GLASS_INK_DARK: u32 = 0x07050c;
/// Verre coupé : la part de l'opacité des taches (écart voulu à la référence, qui n'a rien).
const PLAIN_SHARE: f32 = 0.5;
/// `--lg-ambient-tint-a` : l'opacité d'une teinte d'image (sombre, clair).
const TINT_ALPHA: (f32, f32) = (0.16, 0.07);

/// Une tache : `radial-gradient(<rx> <ry> at <cx> <cy>, …)`, en parts de la boîte.
struct Blob {
    center: (f32, f32),
    radius: (f32, f32),
    /// La couleur de la tache en sombre et en clair (`--brand-accent-rgb` et `--brand-rgb` changent).
    rgb: ([f32; 3], [f32; 3]),
    /// `--lg-ambient-N-a`, sombre et clair.
    alpha: (f32, f32),
}

/// Les cinq taches, dans l'ordre du CSS (la première est peinte DESSUS).
const BLOBS: [Blob; 5] = [
    Blob {
        center: (0.13, 0.15),
        radius: (0.28, 0.41),
        rgb: ([236.0, 72.0, 153.0], [219.0, 39.0, 119.0]),
        alpha: (0.18, 0.08),
    },
    Blob {
        center: (0.47, 0.31),
        radius: (0.24, 0.36),
        rgb: ([139.0, 92.0, 246.0], [124.0, 58.0, 237.0]),
        alpha: (0.13, 0.06),
    },
    Blob {
        center: (0.90, 0.51),
        radius: (0.26, 0.38),
        rgb: ([219.0, 39.0, 119.0], [219.0, 39.0, 119.0]),
        alpha: (0.10, 0.05),
    },
    Blob {
        center: (0.42, 1.01),
        radius: (0.31, 0.35),
        rgb: ([124.0, 58.0, 237.0], [124.0, 58.0, 237.0]),
        alpha: (0.16, 0.07),
    },
    Blob {
        center: (0.67, 0.74),
        radius: (0.19, 0.29),
        rgb: ([168.0, 85.0, 247.0], [168.0, 85.0, 247.0]),
        alpha: (0.10, 0.05),
    },
];

/// Le profil d'une tache le long de son rayon : `a 0%, 0,92a 40%, 0,5a 70%, 0,15a 88%, 0 100%`.
fn falloff(t: f32) -> f32 {
    const STOPS: [(f32, f32); 5] = [(0.0, 1.0), (0.4, 0.92), (0.7, 0.5), (0.88, 0.15), (1.0, 0.0)];
    if t >= 1.0 {
        return 0.0;
    }
    let next = STOPS.iter().position(|(at, _)| *at > t).unwrap_or(STOPS.len() - 1);
    let ((t0, a0), (t1, a1)) = (STOPS[next - 1], STOPS[next]);
    a0 + (a1 - a0) * (t - t0) / (t1 - t0)
}

/// L'habit d'un fond : ce qui change la texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    pub light: bool,
    /// Le verre est allumé : le fond de la référence ; sinon la variante discrète.
    pub glass: bool,
    /// Deux teintes tirées d'une image (affiche, pochette), à la place des taches 2 et 3.
    pub tints: Option<[[u8; 3]; 2]>,
}

impl Look {
    /// L'habit de l'app à cet instant (schéma courant, verre allumé ou non).
    pub fn current(tints: Option<[[u8; 3]; 2]>) -> Self {
        Self {
            light: theme::mode() == ThemeMode::Light,
            glass: crate::glass::enabled(),
            tints,
        }
    }

    /// L'ENCRE de la page sous les taches : `#07050c` sous le verre en sombre, sinon `--surface-0`.
    pub fn ink(&self) -> Rgba {
        if self.glass && !self.light {
            theme::hex(GLASS_INK_DARK)
        } else {
            theme::palette_of(if self.light { ThemeMode::Light } else { ThemeMode::Dark }).surface_0
        }
    }
}

/// La couleur du fond en un point de la boîte (parts 0 → 1), composantes sRGB 0 → 255. PUR.
pub fn color_at(look: Look, x: f32, y: f32) -> [f32; 3] {
    let ink = look.ink();
    let mut color = [ink.r * 255.0, ink.g * 255.0, ink.b * 255.0];
    let share = if look.glass { 1.0 } else { PLAIN_SHARE };
    // Du dessous au dessus : la dernière du CSS d'abord.
    for (index, blob) in BLOBS.iter().enumerate().rev() {
        let (dx, dy) = ((x - blob.center.0) / blob.radius.0, (y - blob.center.1) / blob.radius.1);
        let reach = falloff((dx * dx + dy * dy).sqrt());
        if reach <= 0.0 {
            continue;
        }
        // Une image teinte les taches 2 et 3 (`[data-lg-ambient-tint]`).
        let tint = look.tints.filter(|_| index == 1 || index == 2);
        let (rgb, alpha) = match tint {
            Some(tints) => (
                tints[index - 1].map(f32::from),
                if look.light { TINT_ALPHA.1 } else { TINT_ALPHA.0 },
            ),
            None if look.light => (blob.rgb.1, blob.alpha.1),
            None => (blob.rgb.0, blob.alpha.0),
        };
        let alpha = alpha * share * reach;
        for channel in 0..3 {
            color[channel] += (rgb[channel] - color[channel]) * alpha;
        }
    }
    color
}

/// Un bruit FIXE par texel (−0,5 → 0,5) : le tramage qui casse les paliers d'un dégradé aussi doux.
fn dither(column: u32, row: u32, channel: u32) -> f32 {
    let mut hash = column
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(row.wrapping_mul(0x85EB_CA77))
        .wrapping_add(channel.wrapping_mul(0xC2B2_AE3D));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash & 0xFFFF) as f32 / 65_536.0 - 0.5
}

/// La texture du fond, BGRA opaque, `COLUMNS` × `ROWS`.
pub(super) fn rasterize(look: Look) -> Vec<u8> {
    let mut out = Vec::with_capacity((COLUMNS * ROWS * 4) as usize);
    for row in 0..ROWS {
        let y = (row as f32 + 0.5) / ROWS as f32;
        for column in 0..COLUMNS {
            let x = (column as f32 + 0.5) / COLUMNS as f32;
            let rgb = color_at(look, x, y);
            let byte = |channel: usize| {
                (rgb[channel] + dither(column, row, channel as u32))
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            out.extend_from_slice(&[byte(2), byte(1), byte(0), 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK_GLASS: Look = Look {
        light: false,
        glass: true,
        tints: None,
    };

    #[test]
    fn a_blob_fades_along_the_reference_stops() {
        assert_eq!(falloff(0.0), 1.0);
        assert!((falloff(0.4) - 0.92).abs() < 1e-6);
        assert!((falloff(0.55) - 0.71).abs() < 1e-6);
        assert!((falloff(0.88) - 0.15).abs() < 1e-6);
        assert_eq!(falloff(1.0), 0.0);
        assert_eq!(falloff(3.0), 0.0);
    }

    #[test]
    fn the_glass_backdrop_is_the_reference_one() {
        // Au centre de la première tache (13 %, 15 %), hors de portée des autres : le rose de marque
        // à 0,18 sur l'encre #07050c.
        let at = color_at(DARK_GLASS, 0.13, 0.15);
        for (channel, (ink, rose)) in [(7.0, 236.0), (5.0, 72.0), (12.0, 153.0)].into_iter().enumerate() {
            let expected: f32 = ink + (rose - ink) * 0.18;
            assert!((at[channel] - expected).abs() < 0.01, "{at:?}");
        }
        // Loin de toute tache : l'encre seule.
        assert_eq!(color_at(DARK_GLASS, 0.99, 0.02), [7.0, 5.0, 12.0]);
    }

    #[test]
    fn without_glass_the_backdrop_is_fainter_on_the_ordinary_ink() {
        let plain = Look {
            glass: false,
            ..DARK_GLASS
        };
        let ink = plain.ink();
        assert_eq!((ink.r * 255.0).round(), 11.0);
        let (glass, faint) = (color_at(DARK_GLASS, 0.13, 0.15), color_at(plain, 0.13, 0.15));
        // Le rouge monte moitié moins au-dessus de son encre.
        assert!(
            ((faint[0] - 11.0) / (glass[0] - 7.0) - 0.5).abs() < 0.03,
            "{glass:?} {faint:?}"
        );
    }

    #[test]
    fn an_image_tints_the_second_and_third_blobs_only() {
        let tinted = Look {
            tints: Some([[0, 200, 0], [0, 0, 200]]),
            ..DARK_GLASS
        };
        // Au centre de la deuxième tache : le vert de la teinte, à 0,16.
        let at = color_at(tinted, 0.47, 0.31);
        assert!(at[1] > at[0] && at[1] > at[2], "{at:?}");
        // La première tache garde le rose de marque.
        let first = color_at(tinted, 0.05, 0.05);
        assert!(first[0] > first[1], "{first:?}");
    }

    #[test]
    fn the_texture_is_opaque_and_dithered_by_at_most_one_level() {
        let pixels = rasterize(DARK_GLASS);
        assert_eq!(pixels.len(), (COLUMNS * ROWS * 4) as usize);
        assert!(pixels.as_chunks::<4>().0.iter().all(|texel| texel[3] == 255));
        // Le coin haut droit n'a que l'encre : #07050c à un niveau près.
        let corner = &pixels[((COLUMNS - 1) * 4) as usize..(COLUMNS * 4) as usize];
        assert!(corner[2].abs_diff(7) <= 1 && corner[1].abs_diff(5) <= 1 && corner[0].abs_diff(12) <= 1);
    }
}

//! LES LUMIÈRES de l'ouverture : la lueur de la nuit, l'éclair de l'allumage, le halo d'une étincelle — des disques
//! doux, que GPUI ne sait pas peindre en dégradé. Calculés une fois, petits, agrandis d'autant ; rendus à l'arrivée.
use std::sync::Arc;

use gpui::{RenderImage, Window, rgba};
use tentacle_gpui_kit::images::render_image_from_bgra;

use super::score::{ACCENT, ACCENT_DEEP, ACCENT_LIGHT};

/// Une couleur du centre (0) au bord (1), et son opacité.
type Ring = (f32, u32, f32);

const WHITE: u32 = 0xFFFF_FFFF;
/// Rose au cœur, violet de marque autour, puis rien (`GLOW_STOPS` du mobile).
const GLOW: [Ring; 3] = [(0.0, ACCENT, 0.3), (0.45, ACCENT_DEEP, 0.13), (1.0, ACCENT_DEEP, 0.0)];
/// Blanc, rose clair, rose qui s'éteint (`FLASH_STOPS`).
const FLASH: [Ring; 3] = [(0.0, WHITE, 1.0), (0.35, ACCENT_LIGHT, 0.7), (1.0, ACCENT, 0.0)];
const SPARK: [Ring; 3] = [(0.0, WHITE, 0.55), (0.4, ACCENT_LIGHT, 0.28), (1.0, ACCENT_LIGHT, 0.0)];

pub(super) struct Lights {
    pub glow: Option<Arc<RenderImage>>,
    pub flash: Option<Arc<RenderImage>>,
    pub spark: Option<Arc<RenderImage>>,
}

impl Lights {
    pub(super) fn new() -> Self {
        Self {
            glow: disc(320, &GLOW),
            flash: disc(160, &FLASH),
            spark: disc(64, &SPARK),
        }
    }

    /// L'atlas les rend avec la mémoire.
    pub(super) fn drop_from(self, window: &mut Window) {
        for light in [self.glow, self.flash, self.spark].into_iter().flatten() {
            let _ = window.drop_image(light);
        }
    }
}

/// La couleur (bleu, vert, rouge, opacité ; 0 → 1) à une distance du centre. PUR.
fn color_at(distance: f32, rings: &[Ring]) -> [f32; 4] {
    let shade = |(_, color, opacity): Ring| {
        let color = rgba(color);
        [color.b, color.g, color.r, opacity]
    };
    let after = rings
        .iter()
        .position(|(at, ..)| *at >= distance)
        .unwrap_or(rings.len() - 1);
    if after == 0 {
        return shade(rings[0]);
    }
    let (from, to) = (rings[after - 1], rings[after]);
    let part = ((distance - from.0) / (to.0 - from.0)).clamp(0.0, 1.0);
    let (from, to) = (shade(from), shade(to));
    std::array::from_fn(|index| from[index] + (to[index] - from[index]) * part)
}

fn disc(side: u32, rings: &[Ring]) -> Option<Arc<RenderImage>> {
    let half = side as f32 / 2.0;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    // L'arrondi se répartit d'un point à l'autre (tramage) : pas de cercles dans une lumière aussi faible.
    let mut noise = 0x9E37_79B9_u32;
    for y in 0..side {
        for x in 0..side {
            let distance = ((x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half) / half).min(1.0);
            let [blue, green, red, opacity] = color_at(distance, rings);
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            let grain = (noise & 0xFFFF) as f32 / 65_536.0;
            let level = |value: f32| (value * 255.0).round() as u8;
            pixels.extend([
                level(blue),
                level(green),
                level(red),
                (opacity * 255.0 + grain).floor() as u8,
            ]);
        }
    }
    render_image_from_bgra(side, side, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_goes_from_its_heart_to_nothing() {
        assert_eq!(color_at(0.0, &FLASH), [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(color_at(1.0, &FLASH)[3], 0.0);
        let half_way = color_at(0.175, &FLASH)[3];
        assert!((half_way - 0.85).abs() < 1e-3, "{half_way}");
        assert_eq!(color_at(3.0, &GLOW)[3], 0.0);
    }
}

//! LES COULEURS des bandes : celles des dernières images vues sur cet appareil (`theme::extract`, relues
//! du disque — aucune requête), sinon une suite choisie, celle des films de la maquette.
use gpui::Rgba;
use tentacle_gpui_kit::theme::{Skin, extract, hex, oklch};

use super::timeline::BANDS;

/// Moins de peaux que ça : l'appareil n'a encore rien vu, la suite choisie est plus belle.
const ENOUGH: usize = 8;

const CHOSEN: [u32; 20] = [
    0x1FC3DD, 0x3D5A73, 0xAB946D, 0x5B6B82, 0x1B5E94, 0x4B5753, 0x4A5A22, 0xF2C1D0, 0x5A3C29, 0x4F6F7C, 0xE73E12,
    0xE9EFDC, 0xC5A89D, 0xEFC47E, 0xB5C4C3, 0xAD8A48, 0xD9B995, 0xE2A25C, 0xE6CB0C, 0xFB6B45,
];

/// Deux couleurs par titre : la vive, puis son fond, éclairci pour se lire comme une couleur.
fn pair(skin: Skin) -> [Rgba; 2] {
    [
        skin.key(false),
        oklch::oklch(0.5, (skin.chroma * 1.7).min(0.13), skin.hue, 1.0),
    ]
}

pub(super) fn bands() -> Vec<Rgba> {
    from(&extract::recent(BANDS / 2))
}

/// PUR.
fn from(skins: &[Skin]) -> Vec<Rgba> {
    let colors: Vec<Rgba> = if skins.len() < ENOUGH {
        CHOSEN.map(hex).to_vec()
    } else {
        skins.iter().flat_map(|skin| pair(*skin)).collect()
    };
    colors.into_iter().cycle().take(BANDS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_band_has_a_color_whatever_the_device_knows() {
        for known in [0, 3, ENOUGH, BANDS] {
            assert_eq!(from(&vec![Skin::BRAND; known]).len(), BANDS);
        }
        assert_eq!(from(&[])[0], hex(CHOSEN[0]));
    }
}

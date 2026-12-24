//! LA PÉNOMBRE DERRIÈRE UNE LIGNE : les voiles de la scène suffisent à presque toutes les images. Quand l'une
//! d'elles est vraiment claire SOUS une ligne de faits ou de résumé (des fleurs, un visage, une image blanche), la
//! ligne reçoit une pénombre très étalée, sans bord. Elle ne doit jamais se voir : plafonnée, elle laisse l'image
//! l'emporter ; l'ombre des lettres (`shade`) fait le reste.
//!
//! On juge la clarté du TIERS le plus clair derrière la ligne : c'est là qu'un mot se perd ; un reflet isolé, lui, n'en
//! gêne aucun. L'image est relue une fois, en petit (`images::pixels`).
use gpui::{Bounds, BoxShadow, Div, Pixels, Rgba, Size, div, point, prelude::*, px};
use tentacle_gpui_kit::theme::oklch::{luminance, over};

use super::veils::{EDGE, FOOT, left};

/// Le côté de l'image relue.
pub const SIDE: u32 = 64;
/// En deçà, une ligne se lit mal.
const READABLE: f32 = 4.5;
/// L'opacité la plus forte : au-delà, on la verrait.
const MOST: f32 = 0.45;
/// Elle monte par crans : un passage de couleurs ne la fait pas trembler.
const NOTCH: f32 = 0.05;
/// Son flou (un écart type, chez GPUI), et ce qu'elle déborde de la ligne.
const BLUR: f32 = 32.0;
const SPREAD: f32 = 12.0;

/// Une image relue : ses couleurs, et sa forme (largeur sur hauteur).
pub struct Lights {
    rgba: Vec<u8>,
    aspect: f32,
}

impl Lights {
    /// `rgba` : l'image étirée à `SIDE` × `SIDE`.
    pub fn of(rgba: Vec<u8>, aspect: f32) -> Self {
        Self { rgba, aspect }
    }

    /// La couleur sous ce point de la scène (parts), que l'image couvre en se rognant.
    fn at(&self, x: f32, y: f32, scene: f32) -> Rgba {
        let (across, down) = ((scene / self.aspect).min(1.0), (self.aspect / scene).min(1.0));
        let cell = |v: f32, seen: f32| (((0.5 + (v - 0.5) * seen) * SIDE as f32) as usize).min(SIDE as usize - 1);
        let first = (cell(y, down) * SIDE as usize + cell(x, across)) * 4;
        let channel = |c: usize| f32::from(self.rgba.get(first + c).copied().unwrap_or(0)) / 255.0;
        Rgba {
            r: channel(0),
            g: channel(1),
            b: channel(2),
            a: 1.0,
        }
    }
}

/// Les couleurs qui se composent : la page, le bord du côté de la colonne, l'encre des lignes.
#[derive(Clone, Copy)]
pub struct Inks {
    pub page: Rgba,
    pub edge: Rgba,
    pub text: Rgba,
}

/// L'opacité d'une rampe `(position, opacité)` en ce point.
fn ramp(stops: &[(f32, f32)], at: f32) -> f32 {
    let mut last = stops[0];
    for &stop in stops {
        if at <= stop.0 {
            let span = (stop.0 - last.0).max(f32::EPSILON);
            return last.1 + (stop.1 - last.1) * ((at - last.0) / span).clamp(0.0, 1.0);
        }
        last = stop;
    }
    last.1
}

/// L'opacité de la lueur derrière cette ligne, dans une scène de cette taille ; 0 presque toujours. PUR.
pub fn needed(lights: &Lights, scene: Size<Pixels>, line: Bounds<Pixels>, inks: Inks) -> f32 {
    const COLUMNS: usize = 24;
    const ROWS: usize = 3;
    let (width, height) = (f32::from(scene.width).max(1.0), f32::from(scene.height).max(1.0));
    let across = left(width, f32::from(line.left()));
    let veil = |color: Rgba, a: f32| Rgba { a, ..color };
    let grounds: Vec<Rgba> = (0..COLUMNS * ROWS)
        .map(|at| {
            let (column, row) = ((at % COLUMNS) as f32 + 0.5, (at / COLUMNS) as f32 + 0.5);
            let x = (f32::from(line.left()) + f32::from(line.size.width) * column / COLUMNS as f32) / width;
            let y = (f32::from(line.top()) + f32::from(line.size.height) * row / ROWS as f32) / height;
            let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
            // Dans l'ordre où `veils` les peint.
            let seen = over(veil(inks.page, ramp(&across, x)), lights.at(x, y, width / height));
            let seen = over(veil(inks.edge, ramp(&EDGE, x)), seen);
            over(veil(inks.page, ramp(&FOOT, 1.0 - y)), seen)
        })
        .collect();
    let reads = |a: f32| {
        let light = |ground: &Rgba| luminance(over(veil(inks.page, a), *ground));
        let mut lights: Vec<f32> = grounds.iter().map(light).collect();
        lights.sort_by(|a, b| b.total_cmp(a));
        let brightest = &lights[..lights.len() / 3];
        let mean = brightest.iter().sum::<f32>() / brightest.len() as f32;
        // Un gris de cette clarté : le contraste ne lit qu'elle.
        (luminance(inks.text) + 0.05) / (mean + 0.05) >= READABLE
    };
    let mut a = 0.0;
    while a < MOST && !reads(a) {
        a += NOTCH;
    }
    a.min(MOST)
}

/// La lueur, dans la boîte de sa ligne (`relative()`), sous ses mots.
pub fn glow(page: Rgba, a: f32) -> Option<Div> {
    (a > 0.004).then(|| {
        div().absolute().inset_0().rounded(px(BLUR)).shadow(vec![BoxShadow {
            color: Rgba { a, ..page }.into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(BLUR),
            spread_radius: px(SPREAD),
            inset: false,
        }])
    })
}

#[cfg(test)]
mod tests {
    use gpui::size;
    use tentacle_gpui_kit::theme::hex;

    use super::*;

    fn need(rgb: [u8; 3], glint: bool) -> f32 {
        let mut rgba: Vec<u8> = (0..SIDE * SIDE).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        if glint {
            // Un reflet blanc sous la ligne.
            let first = (36 * SIDE as usize + 20) * 4;
            rgba[first..first + 3].fill(255);
        }
        let inks = Inks {
            page: hex(0x0E1420),
            edge: hex(0x1B1230),
            text: hex(0xC4CBD8),
        };
        let line = Bounds::new(point(px(118.0), px(330.0)), size(px(548.0), px(25.0)));
        needed(&Lights::of(rgba, 1.6), size(px(960.0), px(600.0)), line, inks)
    }

    #[test]
    fn an_ordinary_picture_gets_nothing_even_with_a_glint() {
        assert_eq!(need([60, 110, 120], false), 0.0);
        assert_eq!(need([60, 110, 120], true), 0.0);
    }

    #[test]
    fn snow_gets_a_glow_that_never_passes_its_cap() {
        let snow = need([250, 250, 252], false);
        assert!(snow > 0.0 && snow <= MOST, "{snow}");
    }
}

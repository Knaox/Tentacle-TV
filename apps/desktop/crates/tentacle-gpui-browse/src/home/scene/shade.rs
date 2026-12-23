//! L'OMBRE SOUS LES MOTS : une image claire (la neige de « Caminandes ») garde ses couleurs partout, sauf
//! derrière ce qu'on lit. Une tache de la couleur de la page, aux bords fondus, juste assez dense pour que le
//! texte se lise au point le plus clair ; sur une image sombre, elle n'existe pas.
//!
//! On relit l'image en petit (`images::pixels`), on n'en garde que le plus CLAIR de chaque case — une moyenne
//! raterait un reflet —, on compose les voiles par-dessus, et on cherche l'opacité qui manque.
use gpui::{Bounds, BoxShadow, Div, Pixels, Rgba, Size, div, point, prelude::*, px};
use tentacle_gpui_kit::theme::oklch::{READABLE, contrast, luminance, over};

use super::veils::{EDGE, FOOT, left};

/// Le côté de l'image relue, et celui de la grille qu'on garde.
pub const SIDE: u32 = 128;
const CELLS: usize = 32;
/// Un titre géant se lit dès 3:1 (la norme du grand texte) : l'image garde sa vivacité derrière lui.
const GIANT: f32 = 3.0;
/// L'opacité monte par crans : un passage de couleurs ne la fait pas trembler.
const NOTCH: f32 = 0.04;
/// Au-delà, l'image disparaîtrait.
const MOST: f32 = 0.9;
/// Le fondu de ses bords (l'écart type du flou de GPUI), et ce qu'elle déborde pour être encore pleine sous
/// le premier mot et le dernier.
const BLUR: f32 = 72.0;
const SPREAD: f32 = 84.0;
/// La part d'une tache au bord de son bloc : une gaussienne d'écart type `BLUR`, à `SPREAD` de son bord, dans
/// chaque sens (une ligne seule est plus mince que son flou). Et celle qui arrive au bout du bloc voisin.
const HELD: f32 = 0.78;
const SHARED: f32 = 0.33;

/// Le plus clair de chaque case d'une image, et sa forme (largeur sur hauteur).
pub struct Lights {
    cells: Vec<[u8; 3]>,
    aspect: f32,
}

impl Lights {
    /// `rgba` : l'image étirée à `SIDE` × `SIDE`. PUR.
    pub fn of(rgba: &[u8], aspect: f32) -> Self {
        let step = SIDE as usize / CELLS;
        let light =
            |color: &[u8; 3]| 2126 * u32::from(color[0]) + 7152 * u32::from(color[1]) + 722 * u32::from(color[2]);
        let mut cells = vec![[0; 3]; CELLS * CELLS];
        for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate().take((SIDE * SIDE) as usize) {
            let (x, y) = (at % SIDE as usize / step, at / SIDE as usize / step);
            let color = [pixel[0], pixel[1], pixel[2]];
            let cell = &mut cells[y * CELLS + x];
            if light(&color) > light(cell) {
                *cell = color;
            }
        }
        Self { cells, aspect }
    }

    /// La couleur la plus claire sous ce point de la scène (parts), que l'image couvre en se rognant.
    fn at(&self, x: f32, y: f32, scene: f32) -> Rgba {
        let (across, down) = ((scene / self.aspect).min(1.0), (self.aspect / scene).min(1.0));
        let cell = |v: f32, seen: f32| (((0.5 + (v - 0.5) * seen) * CELLS as f32) as usize).min(CELLS - 1);
        let [r, g, b] = self.cells[cell(y, down) * CELLS + cell(x, across)].map(|v| f32::from(v) / 255.0);
        Rgba { r, g, b, a: 1.0 }
    }
}

/// Les couleurs qui se composent : la page et le bord du côté de la colonne ; et ce qu'on écrit par-dessus.
#[derive(Clone, Copy)]
pub struct Inks {
    pub page: Rgba,
    pub edge: Rgba,
    pub title: Rgba,
    /// Celles du bloc de lecture : les faits, la couleur vive.
    pub text: [Rgba; 2],
}

/// Où l'on écrit : le titre géant, et le bloc de lecture.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Words {
    pub title: Bounds<Pixels>,
    pub reading: Bounds<Pixels>,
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

/// Ce qu'il manque d'ombre sous le titre et sous le bloc de lecture, dans une scène de cette taille. PUR.
pub fn needed(lights: &Lights, scene: Size<Pixels>, words: Words, inks: Inks) -> [f32; 2] {
    let (width, height) = (f32::from(scene.width).max(1.0), f32::from(scene.height).max(1.0));
    let across = left(width, f32::from(words.reading.left()));
    let veil = |color: Rgba, a: f32| Rgba { a, ..color };
    // Le fond le plus clair d'un bloc, voiles compris, dans l'ordre où `veils` les peint.
    let brightest = |block: Bounds<Pixels>| {
        let (x0, x1) = (f32::from(block.left()) / width, f32::from(block.right()) / width);
        let (y0, y1) = (f32::from(block.top()) / height, f32::from(block.bottom()) / height);
        let steps = |from: f32, to: f32| ((to - from) * CELLS as f32 * 1.5).ceil().max(1.0) as usize;
        let (columns, lines) = (steps(x0, x1), steps(y0, y1));
        let points = (0..=columns).flat_map(|column| (0..=lines).map(move |line| (column, line)));
        points
            .map(|(column, line)| {
                let x = (x0 + (x1 - x0) * column as f32 / columns as f32).clamp(0.0, 1.0);
                let y = (y0 + (y1 - y0) * line as f32 / lines as f32).clamp(0.0, 1.0);
                let seen = over(veil(inks.page, ramp(&across, x)), lights.at(x, y, width / height));
                let seen = over(veil(inks.edge, ramp(&EDGE, x)), seen);
                over(veil(inks.page, ramp(&FOOT, 1.0 - y)), seen)
            })
            .max_by(|a, b| luminance(*a).total_cmp(&luminance(*b)))
            .unwrap_or(inks.page)
    };
    let missing = |ground: Rgba, inks_: &[Rgba], least: f32| {
        let reads = |a: f32| {
            let ground = over(veil(inks.page, a), ground);
            inks_.iter().all(|ink| contrast(*ink, ground) >= least)
        };
        let mut a = 0.0;
        while a < MOST && !reads(a) {
            a += NOTCH;
        }
        a
    };
    let (title, reading) = (brightest(words.title), brightest(words.reading));
    // Chacune déborde sous l'autre : ce que l'une donne déjà, l'autre ne le redemande pas.
    let lent = |ground: Rgba, a: f32| over(veil(inks.page, a * SHARED), ground);
    // Ce qui se peint : la tache est plus faible au bord d'un mot qu'en son milieu.
    let painted = |a: f32| (a / HELD).min(MOST);
    let alone = painted(missing(reading, &inks.text, READABLE));
    let above = painted(missing(lent(title, alone), &[inks.title], GIANT));
    [above, painted(missing(lent(reading, above), &inks.text, READABLE))]
}

/// Une tache, sous des mots.
pub fn shade(block: Bounds<Pixels>, page: Rgba, a: f32) -> Option<Div> {
    (a > 0.004).then(|| {
        div()
            .absolute()
            .left(block.left())
            .top(block.top())
            .w(block.size.width)
            .h(block.size.height)
            .rounded(px(BLUR))
            .shadow(vec![BoxShadow {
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

    const WIDE: f32 = 16.0 / 9.0;

    /// Une image unie, avec un reflet blanc au point `glint` (parts).
    fn picture(rgb: [u8; 3], glint: Option<(f32, f32)>) -> Lights {
        let mut rgba: Vec<u8> = (0..SIDE * SIDE).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        if let Some((x, y)) = glint {
            let at = |v: f32| (v * SIDE as f32) as usize;
            let first = (at(y) * SIDE as usize + at(x)) * 4;
            rgba[first..first + 3].fill(255);
        }
        Lights::of(&rgba, WIDE)
    }

    fn need(lights: &Lights) -> [f32; 2] {
        let inks = Inks {
            page: hex(0x0E1420),
            edge: hex(0x1B1230),
            title: hex(0xF6F7FA),
            text: [hex(0xC4CBD8), hex(0xF0705A)],
        };
        let words = Words {
            title: Bounds::new(point(px(260.0), px(350.0)), size(px(640.0), px(130.0))),
            reading: Bounds::new(point(px(260.0), px(490.0)), size(px(560.0), px(150.0))),
        };
        needed(lights, size(px(1440.0), px(810.0)), words, inks)
    }

    #[test]
    fn a_dark_picture_gets_no_shade_and_snow_gets_enough() {
        assert_eq!(need(&picture([14, 40, 52], None)), [0.0, 0.0]);
        let snow = need(&picture([250, 250, 252], None));
        assert!(snow.iter().all(|a| *a > 0.0 && *a <= MOST), "{snow:?}");
    }

    #[test]
    fn one_glint_under_a_word_is_enough_and_one_elsewhere_is_not() {
        // Sous le résumé, à (0,4 ; 0,72) de la scène ; puis dans le ciel, à droite.
        assert!(need(&picture([14, 40, 52], Some((0.4, 0.72))))[1] > 0.0);
        assert_eq!(need(&picture([14, 40, 52], Some((0.8, 0.2)))), [0.0, 0.0]);
    }
}

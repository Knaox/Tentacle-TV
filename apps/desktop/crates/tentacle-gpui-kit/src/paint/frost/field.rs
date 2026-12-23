//! La matière d'une plaque, sa part PURE : la couleur de ce qui est DERRIÈRE elle en un point de la
//! fenêtre, comme un grand flou la donnerait, et la teinte posée par-dessus.
use gpui::Rgba;

use crate::ribbon::{ACROSS, Matter, ROWS};
use crate::theme::oklch::{contrast, over};

/// `saturate(1.7)` de la maquette. L'image réduite est déjà pesée par ses couleurs (`strip::mean`) : un peu
/// moins suffit pour le même œil.
const SATURATION: f32 = 1.5;
/// Le contraste d'un texte sur la plaque, au pire endroit.
pub(super) const READABLE: f32 = crate::theme::oklch::READABLE;
/// Le même, visé SOUS le vrai verre en clair : il rend la couleur demandée à quelques points près, et
/// toujours un peu plus sombre (mesuré : 4,3 pour 4,6 demandés).
pub(super) const READABLE_UNDER_GLASS: f32 = 5.1;

/// Une image passée sous les plaques : ses couleurs, et la part qu'on en voit (0 → 1, un fondu).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Picture {
    pub matter: Matter,
    pub share: f32,
}

impl Picture {
    /// De l'une à l'autre ; une absente n'a pas de couleurs à elle : elle prend celles de l'autre.
    pub(super) fn mix(from: Option<Self>, to: Option<Self>, t: f32) -> Option<Self> {
        let (a, b) = match (from, to) {
            (None, None) => return None,
            (Some(a), None) => (a, Self { share: 0.0, ..a }),
            (None, Some(b)) => (Self { share: 0.0, ..b }, b),
            (Some(a), Some(b)) => (a, b),
        };
        let lerp = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
        let matter = std::array::from_fn(|cell| std::array::from_fn(|c| lerp(a.matter[cell][c], b.matter[cell][c])));
        let share = a.share + (b.share - a.share) * t;
        (share > 0.0).then_some(Self { matter, share })
    }

    /// La couleur de l'image en (`x`, `y`), parts de la fenêtre : entre ses cases, on fond.
    fn at(&self, x: f32, y: f32) -> Rgba {
        let axis = |v: f32, cells: usize| {
            let at = (v * cells as f32 - 0.5).clamp(0.0, cells as f32 - 1.0);
            let low = at.floor() as usize;
            (low, (low + 1).min(cells - 1), at - at.floor())
        };
        let (left, right, dx) = axis(x, ACROSS);
        let (top, bottom, dy) = axis(y, ROWS);
        let cell = |row: usize, column: usize, c: usize| f32::from(self.matter[row * ACROSS + column][c]);
        let channel = |c: usize| {
            let high = cell(top, left, c) * (1.0 - dx) + cell(top, right, c) * dx;
            let low = cell(bottom, left, c) * (1.0 - dx) + cell(bottom, right, c) * dx;
            (high * (1.0 - dy) + low * dy) / 255.0
        };
        Rgba {
            r: channel(0),
            g: channel(1),
            b: channel(2),
            a: 1.0,
        }
    }
}

/// Une suite de `(position, opacité)` : l'opacité à cette position.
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

/// Les voiles d'une scène (`.art::after`) : le bord de la page se souvient du thème ; la gauche et le bas
/// s'enfoncent dans la page.
const EDGE: [(f32, f32); 3] = [(0.0, 0.72), (0.16, 0.5), (0.34, 0.0)];
const LEFT: [(f32, f32); 4] = [(0.0, 0.3), (0.17, 0.58), (0.34, 0.46), (0.64, 0.0)];
const BOTTOM: [(f32, f32); 4] = [(0.02, 1.0), (0.2, 0.8), (0.42, 0.28), (0.64, 0.0)];

/// La scène d'un film en ce point, sur `page` (l'aplat et ses lumières). `y` : dans la scène, qui
/// défile avec la page — passé 1, il n'y a plus que la page.
pub(super) fn scene(picture: &Picture, page: Rgba, edge: Rgba, x: f32, y: f32) -> Rgba {
    let veil = |color: Rgba, a: f32| Rgba { a, ..color };
    let image = picture.at(x, y.clamp(0.0, 1.0));
    let seen = over(veil(page, ramp(&BOTTOM, 1.0 - y)), image);
    let seen = over(veil(page, ramp(&LEFT, x)), seen);
    let seen = over(veil(edge, ramp(&EDGE, x)), seen);
    over(
        veil(seen, picture.share * (1.0 - ((y - 0.96) / 0.12).clamp(0.0, 1.0))),
        page,
    )
}

/// `from` à `share` du chemin vers `to`.
pub(super) fn toward(from: Rgba, to: Rgba, share: f32) -> Rgba {
    over(Rgba { a: share, ..to }, from)
}

/// `saturate()` de CSS.
fn saturate(color: Rgba) -> Rgba {
    let gray = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
    let push = |v: f32| (gray + (v - gray) * SATURATION).clamp(0.0, 1.0);
    Rgba {
        r: push(color.r),
        g: push(color.g),
        b: push(color.b),
        a: 1.0,
    }
}

/// La plaque en quelques points : la teinte sur ce qui est derrière, avivé. Elle s'épaissit, partout
/// d'autant, si un texte `ink` ne s'y lisait plus en un seul de ces points.
pub(super) fn plate(tint: Rgba, ink: Rgba, behind: &[Rgba], readable: f32) -> Vec<Rgba> {
    let lively: Vec<Rgba> = behind.iter().map(|color| saturate(*color)).collect();
    let mut tint = tint;
    loop {
        let plate: Vec<Rgba> = lively.iter().map(|color| over(tint, *color)).collect();
        if tint.a >= 1.0 || plate.iter().all(|ground| contrast(ink, *ground) >= readable) {
            return plate;
        }
        tint.a = (tint.a + 0.04).min(1.0);
    }
}

/// Ce qu'un verre d'AppKit fait de son dessous, mesuré sur des aplats (macOS 26.6) : `dessous × gain +
/// lift`. Un verre MINCE (son petit côté sous 76 points : un bouton, la colonne repliée) n'est pas le même
/// que les autres : « clair », il blanchit tout dès que la fenêtre est active — il se prend « normal ».
#[derive(Clone, Copy, Debug)]
pub(super) struct Curve {
    lift: f32,
    gain: f32,
}

/// Le verre « clair », au-delà. Les mêmes chiffres dans les deux schémas.
const WIDE: Curve = Curve {
    lift: 0.075,
    gain: 1.03,
};
/// Le verre « normal », mince : entre la fenêtre active (0,33) et l'autre (0,48).
const SLIM_DARK: Curve = Curve { lift: 0.07, gain: 0.4 };
const SLIM_LIGHT: Curve = Curve {
    lift: 0.56,
    gain: 0.353,
};

/// Le petit côté sous lequel AppKit traite un verre en objet mince (mesuré : 64 l'est, 80 non).
const SLIM: f32 = 76.0;

pub(super) fn slim(width: f32, height: f32) -> bool {
    width.min(height) < SLIM
}

pub(super) fn curve(slim: bool, light: bool) -> Curve {
    match (slim, light) {
        (false, _) => WIDE,
        (true, false) => SLIM_DARK,
        (true, true) => SLIM_LIGHT,
    }
}

/// Ce qu'il faut peindre sous le verre pour y VOIR `color`. PUR, testé.
pub(super) fn before_glass(color: Rgba, a: f32, curve: Curve) -> Rgba {
    let back = |v: f32| ((v - curve.lift) / curve.gain).clamp(0.0, 1.0);
    Rgba {
        r: back(color.r),
        g: back(color.g),
        b: back(color.b),
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::themes;

    fn flat(rgb: [u8; 3]) -> Picture {
        Picture {
            matter: [rgb; ROWS * ACROSS],
            share: 1.0,
        }
    }

    const PAGE: Rgba = Rgba {
        r: 0.05,
        g: 0.05,
        b: 0.08,
        a: 1.0,
    };

    #[test]
    fn the_film_shows_through_at_the_top_and_not_at_the_bottom() {
        let blue = flat([20, 160, 240]);
        let (high, low) = (scene(&blue, PAGE, PAGE, 0.1, 0.05), scene(&blue, PAGE, PAGE, 0.1, 0.99));
        assert!(high.b > low.b + 0.1);
        assert!((low.b - PAGE.b).abs() < 0.02);
        // Défilée, la scène n'est plus là.
        assert_eq!(scene(&blue, PAGE, PAGE, 0.1, 1.2), PAGE);
    }

    #[test]
    fn a_picture_comes_and_goes_without_a_jump() {
        let picture = Some(flat([200, 80, 20]));
        assert_eq!(Picture::mix(picture, None, 1.0), None);
        assert_eq!(Picture::mix(None, picture, 1.0), picture);
        assert_eq!(Picture::mix(None, picture, 0.25).map(|half| half.share), Some(0.25));
        assert_eq!(Picture::mix(None, None, 0.5), None);
    }

    #[test]
    fn the_glass_gives_back_the_color_one_asked_for() {
        for (curve, seen) in [
            (WIDE, [0.1, 0.3, 0.9]),
            (SLIM_DARK, [0.1, 0.2, 0.4]),
            (SLIM_LIGHT, [0.6, 0.8, 0.9]),
        ] {
            for v in seen {
                let under = before_glass(
                    Rgba {
                        r: v,
                        g: v,
                        b: v,
                        a: 1.0,
                    },
                    1.0,
                    curve,
                );
                assert!((under.r * curve.gain + curve.lift - v).abs() < 1e-5);
            }
        }
        // Plus sombre que ce que le verre sait rendre : le noir.
        assert_eq!(before_glass(Rgba { r: 0.02, ..PAGE }, 1.0, WIDE).r, 0.0);
        assert!(slim(300.0, 42.0) && slim(64.0, 880.0) && !slim(216.0, 880.0));
    }

    /// Une scène toute blanche, rouge, jaune… : le plus discret des textes se lit partout.
    #[test]
    fn the_quietest_text_reads_on_every_plate() {
        let worst = [[255, 255, 255], [255, 230, 0], [255, 30, 30], [0, 0, 0], [40, 255, 120]];
        for theme in &themes::READY {
            for (palette, soft) in [(theme.skin.dark(), 0.52), (theme.skin.light(), 0.58)] {
                let tint = Rgba {
                    a: soft,
                    ..palette.glass_tint
                };
                for rgb in worst {
                    let points = [0.0, 0.3, 0.6, 1.0].map(|y| scene(&flat(rgb), palette.surface_0, PAGE, 0.5, y));
                    for ground in plate(tint, palette.text_tertiary, &points, READABLE) {
                        assert!(contrast(palette.text_tertiary, ground) >= 4.5, "{} {rgb:?}", theme.id);
                    }
                }
            }
        }
    }
}

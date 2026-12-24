//! LES TRAITS du spectre : où ils tombent, et comment ils se peignent.
use gpui::Entity;
use gpui::{Bounds, Pixels, Rgba, Window, fill, point, px, size};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::theme::extract::{TINTS, Tone};

pub(super) const RADIUS: f32 = 14.0;
/// Le trait visé prend 3,4 parts (`flex-grow: 3.4`) ; dans une grande bibliothèque, assez pour se voir.
const GROWN: f32 = 3.4;
const GROWN_LEAST: f32 = 34.0;
/// Ce qu'on rend d'éclat à la couleur moyenne d'une affiche.
const VIVID: f32 = 1.5;
/// La largeur d'un aplat.
const STRIPE: f32 = 2.5;

pub(super) struct Band {
    pub tints: [Rgba; TINTS],
    /// Leur moyenne, ravivée : tout ce qu'il reste d'un titre quand mille se partagent la largeur.
    pub whole: Rgba,
    pub card: Entity<TitleCard>,
}

impl Band {
    pub fn new(tone: Tone, card: Entity<TitleCard>) -> Self {
        let color = |rgb: [u8; 3]| Rgba {
            r: f32::from(rgb[0]) / 255.0,
            g: f32::from(rgb[1]) / 255.0,
            b: f32::from(rgb[2]) / 255.0,
            a: 1.0,
        };
        let tints = tone.tints.map(color);
        let part = |of: fn(&Rgba) -> f32| tints.iter().map(of).sum::<f32>() / TINTS as f32;
        // Une moyenne est toujours boueuse : on lui rend son éclat.
        let (r, g, b) = (part(|c| c.r), part(|c| c.g), part(|c| c.b));
        let mean = (r + g + b) / 3.0;
        let vivid = |v: f32| (mean + (v - mean) * VIVID).clamp(0.0, 1.0);
        let whole = Rgba {
            r: vivid(r),
            g: vivid(g),
            b: vivid(b),
            a: 1.0,
        };
        Self { tints, whole, card }
    }
}

/// Où tombent les traits : le bord gauche de chacun, et la fin du dernier. PUR.
pub(super) fn edges(count: usize, share: f32, wide: &[(usize, f32)]) -> Vec<f32> {
    // Ce que les traits visés prennent, les autres le rendent à parts égales.
    let grown = |index: usize| {
        let extra = (share * GROWN).max(GROWN_LEAST) - share;
        wide.iter()
            .filter(|(at, _)| *at == index)
            .map(|(_, t)| extra * t)
            .sum::<f32>()
    };
    let whole = share * count as f32;
    let taken: f32 = wide.iter().map(|(at, _)| grown(*at)).sum();
    let scale = whole / (whole + taken).max(1.0);
    let mut x = 0.0;
    let mut out = Vec::with_capacity(count + 1);
    out.push(0.0);
    for index in 0..count {
        x += (share + grown(index)) * scale;
        out.push(x);
    }
    out
}

/// Peint les traits dans `bounds`, ses coins ronds taillés colonne par colonne (GPUI ne rogne pas à l'arrondi).
pub(super) fn paint(bands: &[Band], edges: &[f32], bounds: Bounds<Pixels>, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let radius = RADIUS.min(height / 2.0);
    let inset = |x: f32| {
        let into = radius - x.min(width - x);
        if into <= 0.0 {
            0.0
        } else {
            radius - (radius * radius - into * into).max(0.0).sqrt()
        }
    };
    let mut column = |from: f32, to: f32, color: Rgba| {
        let cut = inset((from + to) / 2.0);
        let origin = point(bounds.left() + px(from), bounds.top() + px(cut));
        let place = Bounds::new(origin, size(px(to - from), px(height - cut * 2.0)));
        window.paint_quad(fill(place, color));
    };
    for (index, band) in bands.iter().enumerate() {
        let (from, to) = (edges[index], edges[index + 1]);
        let stripes = (((to - from) / STRIPE).round() as usize).clamp(1, TINTS * 2);
        let step = (to - from) / stripes as f32;
        for stripe in 0..stripes {
            let color = if stripes < 3 {
                band.whole
            } else {
                band.tints[stripe % TINTS]
            };
            let (from, to) = (from + step * stripe as f32, from + step * (stripe + 1) as f32);
            if from < radius || to > width - radius {
                // Dans un coin : par demi-points, l'arrondi se lit comme une courbe.
                let mut x = from;
                while x < to {
                    let end = (x + 0.5).min(to);
                    column(x, end, color);
                    x = end;
                }
            } else {
                column(from, to, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aimed_band_grows_and_the_whole_keeps_its_width() {
        let rest = edges(20, 57.0, &[]);
        assert_eq!((rest.len(), rest[0]), (21, 0.0));
        assert!((rest[20] - 1140.0).abs() < 0.1);
        let aimed = edges(20, 57.0, &[(4, 1.0)]);
        assert!((aimed[20] - 1140.0).abs() < 0.1);
        let ratio = (aimed[5] - aimed[4]) / (aimed[1] - aimed[0]);
        assert!((ratio - GROWN).abs() < 0.01, "{ratio}");
        // Mille titres d'un point : le trait visé se voit.
        let thousand = edges(1000, 1.14, &[(500, 1.0)]);
        assert!(thousand[501] - thousand[500] > 30.0);
        assert!((thousand[1000] - 1140.0).abs() < 0.2);
    }
}

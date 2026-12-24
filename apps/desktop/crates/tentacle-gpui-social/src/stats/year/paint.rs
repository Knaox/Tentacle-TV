//! Le DESSIN de la frise : des rectangles peints d'un coup, jamais un élément par jour — 365 colonnes et
//! leurs bandes coûtent une seule passe.
use std::ops::Range;

use gpui::{Bounds, Corners, Pixels, Rgba, Window, fill, point, px, size};
use tentacle_gpui_kit::motion::mover;

/// Une colonne prête à peindre : sa hauteur (part de la frise), la part mesurée, ses bandes.
pub struct Bar {
    pub height: f32,
    /// Ce qui est estimé, en haut de la colonne (part de SA hauteur).
    pub estimated: f32,
    /// `(de, à, couleur)`, en parts de sa largeur : elles la couvrent toute.
    pub bands: Vec<(f32, f32, Rgba)>,
}

/// L'écart entre deux colonnes : 1 point quand elles sont des centaines, davantage pour douze mois.
pub fn gap(count: usize, width: f32) -> f32 {
    let step = width / count.max(1) as f32;
    if step < 8.0 {
        (step * 0.3).min(1.0)
    } else {
        (step * 0.12).min(8.0)
    }
}

/// Le bord gauche et la largeur de la colonne `rank`.
pub fn span(rank: usize, count: usize, width: f32) -> (f32, f32) {
    let gap = gap(count, width);
    let step = (width + gap) / count.max(1) as f32;
    (step * rank as f32, (step - gap).max(0.5))
}

/// La colonne sous `x` ; les écarts reviennent à la colonne de gauche.
pub fn rank_at(x: f32, count: usize, width: f32) -> Option<usize> {
    if count == 0 || !(0.0..=width).contains(&x) {
        return None;
    }
    let step = (width + gap(count, width)) / count as f32;
    Some(((x / step) as usize).min(count - 1))
}

/// Au-dessus de cette largeur, une colonne se file en traits de `STROKE` points, le filet compris.
const STROKES_FROM: f32 = 40.0;
const STROKE: f32 = 4.0;
const SLIT: f32 = 1.2;

/// Une couleur sous le pointeur s'avive ; les autres reculent à peine.
fn lift(color: Rgba, hovered: Option<bool>) -> Rgba {
    match hovered {
        Some(true) => Rgba {
            r: color.r + (1.0 - color.r) * 0.22,
            g: color.g + (1.0 - color.g) * 0.22,
            b: color.b + (1.0 - color.b) * 0.22,
            a: (color.a * 1.5).min(1.0),
        },
        Some(false) => Rgba {
            a: color.a * 0.72,
            ..color
        },
        None => color,
    }
}

/// Ce que la frise met sur l'estimé : la page, à moitié — la même couleur, en veilleuse.
const VEIL: f32 = 0.45;

/// La frise pousse en autant de parts, de gauche à droite.
pub const PARTS: usize = 24;

/// `key` : ce qui la fait pousser (`motion::mover`), part par part ; sinon elle est posée.
pub fn paint(
    bars: &[Bar],
    hovered: Option<usize>,
    inks: (Rgba, Rgba),
    area: Bounds<Pixels>,
    key: u64,
    window: &mut Window,
) {
    let each = bars.len().div_ceil(PARTS).max(1);
    for part in 0..bars.len().div_ceil(each) {
        let ranks = part * each..((part + 1) * each).min(bars.len());
        window.with_scene_move(mover::key((key, part)), area, |window| {
            columns(bars, ranks, hovered, inks, area, window);
        });
    }
}

fn columns(
    bars: &[Bar],
    ranks: Range<usize>,
    hovered: Option<usize>,
    (page, floor): (Rgba, Rgba),
    area: Bounds<Pixels>,
    window: &mut Window,
) {
    let (width, height) = (f32::from(area.size.width), f32::from(area.size.height));
    for (rank, bar) in bars.iter().enumerate().take(ranks.end).skip(ranks.start) {
        let (left, wide) = span(rank, bars.len(), width);
        // Un pas sans rien laisse sa trace au sol : le temps passe, même sans film.
        let tall = (bar.height * height).max(2.0);
        let top = height - tall;
        let boxed = |from: f32, to: f32, y: f32, h: f32| {
            Bounds::new(
                area.origin + point(px(left + wide * from), px(y)),
                size(px((wide * (to - from)).max(0.5)), px(h)),
            )
        };
        if bar.bands.is_empty() {
            window.paint_quad(fill(boxed(0.0, 1.0, top, tall), floor));
            continue;
        }
        let radius = px((wide * 0.16).clamp(1.0, 7.0)).min(px(tall / 2.0));
        let round = |from: f32, to: f32| Corners {
            top_left: if from <= 0.0 { radius } else { px(0.0) },
            top_right: if to >= 0.999 { radius } else { px(0.0) },
            ..Default::default()
        };
        for (from, to, color) in &bar.bands {
            let color = lift(*color, hovered.map(|one| one == rank));
            if wide < STROKES_FROM {
                let quad = fill(boxed(*from, *to, top, tall), color);
                window.paint_quad(quad.corner_radii(round(*from, *to)));
                continue;
            }
            // Une large colonne se file en traits, comme le ruban d'un film.
            let count = (((to - from) * wide / STROKE).round() as usize).max(1);
            let step = (to - from) / count as f32;
            for rank in 0..count {
                let left = from + step * rank as f32;
                let right = left + step * (1.0 - SLIT / STROKE);
                let quad = fill(boxed(left, right, top, tall), color);
                window.paint_quad(quad.corner_radii(Corners {
                    top_left: px(1.5),
                    top_right: px(1.5),
                    ..Default::default()
                }));
            }
        }
        if bar.estimated > 0.001 {
            let veil = Rgba { a: VEIL, ..page };
            window.paint_quad(fill(boxed(0.0, 1.0, top, tall * bar.estimated), veil));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_hundred_and_sixty_five_columns_fill_the_page_and_answer_the_pointer() {
        for (count, width) in [(365, 1140.0_f32), (30, 1140.0), (12, 780.0), (1, 780.0)] {
            let (left, wide) = span(count - 1, count, width);
            assert!((left + wide - width).abs() < 0.01, "{count}");
            for rank in [0, count / 2, count - 1] {
                let (left, wide) = span(rank, count, width);
                assert_eq!(rank_at(left + wide / 2.0, count, width), Some(rank));
            }
        }
        assert_eq!(rank_at(-1.0, 12, 780.0), None);
        assert_eq!(rank_at(1.0, 0, 780.0), None);
    }
}

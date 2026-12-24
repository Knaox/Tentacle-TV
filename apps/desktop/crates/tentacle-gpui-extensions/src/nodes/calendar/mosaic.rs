//! LA MOSAÏQUE d'une case : où vont ses affiches, et lesquels de leurs coins suivent l'arrondi. Tout est PUR.
use gpui::{Corners, Pixels, px};

use super::cell::RADIUS;

/// Le filet entre deux affiches d'une même case.
const SEAM: f32 = 2.0;

/// Une affiche dans sa case : son bord gauche, son haut, sa largeur, sa hauteur.
pub(super) type Tile = (f32, f32, f32, f32);

/// La mosaïque d'une case de `width` × `height` pour `count` affiches (quatre au plus). PUR, testé.
pub(super) fn tiles(count: usize, width: f32, height: f32) -> Vec<Tile> {
    let (half, tall) = ((width - SEAM) / 2.0, (height - SEAM) / 2.0);
    let (right, low) = (half + SEAM, tall + SEAM);
    match count {
        0 => Vec::new(),
        1 => vec![(0.0, 0.0, width, height)],
        2 => vec![(0.0, 0.0, half, height), (right, 0.0, half, height)],
        3 => vec![
            (0.0, 0.0, half, height),
            (right, 0.0, half, tall),
            (right, low, half, tall),
        ],
        _ => vec![
            (0.0, 0.0, half, tall),
            (right, 0.0, half, tall),
            (0.0, low, half, tall),
            (right, low, half, tall),
        ],
    }
}

/// Les coins d'une affiche qui touche ceux de sa case. PUR, testé.
pub(super) fn corners((x, y, w, h): Tile, width: f32, height: f32) -> Corners<Pixels> {
    let at = |touches: bool| px(if touches { RADIUS } else { 0.0 });
    let (left, top) = (x <= 0.0, y <= 0.0);
    let (right, bottom) = (x + w >= width - 0.5, y + h >= height - 0.5);
    Corners {
        top_left: at(left && top),
        top_right: at(right && top),
        bottom_right: at(right && bottom),
        bottom_left: at(left && bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_posters_of_a_day_fill_its_cell() {
        for count in 1..=6 {
            let tiles = tiles(count, 150.0, 190.0);
            assert_eq!(tiles.len(), count.min(4));
            let area: f32 = tiles.iter().map(|(_, _, w, h)| w * h).sum();
            assert!(area > 150.0 * 190.0 * 0.96, "{count} : {area}");
        }
        assert!(tiles(0, 150.0, 190.0).is_empty());
    }

    #[test]
    fn only_the_corners_of_the_cell_are_round() {
        let four = tiles(4, 150.0, 190.0);
        let first = corners(four[0], 150.0, 190.0);
        assert_eq!(
            (first.top_left, first.top_right, first.bottom_left),
            (px(RADIUS), px(0.0), px(0.0))
        );
        let last = corners(four[3], 150.0, 190.0);
        assert_eq!((last.bottom_right, last.top_right), (px(RADIUS), px(0.0)));
    }
}

//! LES BANDES, peintes d'un seul tenant : une bande sur deux monte, l'autre descend ; celles du milieu
//! viennent des deux bords et s'arrêtent au cadre de la mascotte. Derrière une bande qui ne s'est pas
//! encore fermée, l'encre ; derrière une bande qui s'ouvre, l'app.
use gpui::{Bounds, IntoElement, Pixels, Rgba, Size, Styled, Window, canvas, fill, point, px, size};
use tentacle_gpui_kit::paint::ambient;

use super::timeline::{BANDS, Moment};

/// Le cadre d'encre autour de la mascotte et du nom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    pub mascot: f32,
    pub width: f32,
    pub height: f32,
}

impl Frame {
    /// La mascotte fait 230 dans une fenêtre de 1440 (`.opn`), moins dans une petite.
    pub fn of(viewport: Size<Pixels>) -> Self {
        let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
        let mascot = (height * 0.25).clamp(130.0, 260.0);
        Self {
            mascot,
            width: (mascot * 1.9).max(width * 0.32),
            height: mascot * 1.9,
        }
    }
}

/// Une bande : son bord gauche, sa largeur (jointives, au point près).
fn slot(index: usize, width: f32) -> (f32, f32) {
    let edge = |index: usize| (width * index as f32 / BANDS as f32).round();
    (edge(index), edge(index + 1) - edge(index))
}

/// Les morceaux d'une bande fermée à `closed` : `(haut, hauteur)`. PUR.
fn pieces(index: usize, framed: Option<(f32, f32)>, closed: f32, height: f32) -> Vec<(f32, f32)> {
    match framed {
        Some((top, bottom)) => {
            let (above, below) = (top * closed, (height - bottom) * closed);
            vec![(0.0, above), (height - below, below)]
        }
        None if index.is_multiple_of(2) => vec![(height * (1.0 - closed), height * closed)],
        None => vec![(0.0, height * closed)],
    }
}

pub(super) fn curtains(moment: Moment, colors: Vec<Rgba>, window: &Window) -> impl IntoElement {
    let frame = Frame::of(window.viewport_size());
    canvas(
        |_, _, _| (),
        move |room, (), window, _| {
            let (width, height) = (f32::from(room.size.width), f32::from(room.size.height));
            let ink = ambient::ink();
            let (top, bottom) = ((height - frame.height) / 2.0, (height + frame.height) / 2.0);
            let (left, right) = ((width - frame.width) / 2.0, (width + frame.width) / 2.0);
            let mut paint = |x: f32, y: f32, w: f32, h: f32, color: Rgba| {
                if w > 0.0 && h > 0.0 && color.a > 0.0 {
                    let bounds = Bounds::new(room.origin + point(px(x), px(y)), size(px(w), px(h)));
                    window.paint_quad(fill(bounds, color));
                }
            };
            for index in 0..BANDS {
                let (x, w) = slot(index, width);
                let band = moment.band(index);
                // Les colonnes qui touchent le cadre s'arrêtent à ses bords.
                let framed = (x + w > left + 1.0 && x < right - 1.0).then_some((top.round(), bottom.round()));
                if !band.reveals {
                    paint(x, 0.0, w, height, ink);
                } else if framed.is_some() {
                    let faded = Rgba {
                        a: moment.window(),
                        ..ink
                    };
                    paint(x, top.round(), w, bottom.round() - top.round(), faded);
                }
                let Some(color) = colors.get(index).copied() else {
                    continue;
                };
                for (y, h) in pieces(index, framed, band.closed, height) {
                    paint(x, y, w, h, color);
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_cover_the_whole_width_without_a_gap() {
        for width in [960.0, 1440.0, 1717.0] {
            let slots: Vec<_> = (0..BANDS).map(|index| slot(index, width)).collect();
            assert_eq!(slots[0].0, 0.0);
            for pair in slots.windows(2) {
                assert_eq!(pair[0].0 + pair[0].1, pair[1].0);
            }
            assert_eq!(slots[BANDS - 1].0 + slots[BANDS - 1].1, width);
        }
    }

    #[test]
    fn closed_a_band_covers_everything_but_the_frame() {
        assert_eq!(pieces(0, None, 1.0, 900.0), [(0.0, 900.0)]);
        assert_eq!(pieces(1, None, 1.0, 900.0), [(0.0, 900.0)]);
        assert_eq!(
            pieces(20, Some((236.0, 664.0)), 1.0, 900.0),
            [(0.0, 236.0), (664.0, 236.0)]
        );
        // L'une monte, l'autre descend.
        assert_eq!(pieces(0, None, 0.25, 900.0), [(675.0, 225.0)]);
        assert_eq!(pieces(1, None, 0.25, 900.0), [(0.0, 225.0)]);
    }

    #[test]
    fn the_frame_fits_the_smallest_window() {
        let frame = Frame::of(size(px(960.0), px(600.0)));
        assert!(frame.height < 400.0 && frame.width < 480.0);
    }
}

//! LE RAYON des épisodes : il monte du pied, juste au-dessus de la barre, et laisse tout le haut au film. Pas de
//! plaque : les images se posent sur un voile, le même avec ou sans verre. Ici ses mesures et ses places — PUR —, et
//! son voile.
//!
//! Les cartes ont toutes la même largeur : la place de chacune se calcule, et seules celles qu'on voit existent.

use std::ops::Range;

use gpui::{Bounds, Div, Pixels, Size, Styled, canvas, div, fill, point, prelude::*, px, size};

use super::scrim;
use super::tokens::{INLINE, panel_bottom, shade};

/// L'écart d'une carte à l'autre.
pub const GAP: f32 = 16.0;
/// La ligne des saisons, et l'air entre elle et les images : l'anneau de l'épisode en cours y tient.
pub const HEAD: f32 = 36.0;
pub const HEAD_GAP: f32 = 14.0;
/// Sous l'image : l'air, la ligne du titre, la ligne d'après.
pub const WORDS_GAP: f32 = 10.0;
pub const TITLE_LINE: f32 = 20.0;
pub const META_LINE: f32 = 18.0;
/// Le voile monte plus haut que le rayon, pour naître de rien.
const RISE: f32 = 150.0;
/// Ce qu'on construit hors de l'écran, de chaque côté.
const MARGIN: f32 = 120.0;

/// Le rayon, à la mesure de la fenêtre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shelf {
    /// La largeur de la fenêtre : les cartes vont d'un bord à l'autre.
    pub room: f32,
    pub card: f32,
}

impl Shelf {
    pub fn of(area: Size<Pixels>) -> Self {
        let room = f32::from(area.width);
        Self {
            room,
            card: (room * 0.172).clamp(190.0, 340.0).round(),
        }
    }

    /// Une image 16:9.
    pub fn picture(self) -> f32 {
        (self.card * 9.0 / 16.0).round()
    }

    /// Une carte entière : son image et ses mots.
    pub fn card_height(self) -> f32 {
        self.picture() + WORDS_GAP + TITLE_LINE + META_LINE
    }

    pub fn height(self) -> f32 {
        HEAD + HEAD_GAP + self.card_height()
    }

    /// Où la carte `rank` commence, dans la bande.
    pub fn left(self, rank: usize) -> f32 {
        f32::from(INLINE) + rank as f32 * (self.card + GAP)
    }

    /// La longueur de la bande de `count` cartes, marges comprises.
    pub fn length(self, count: usize) -> f32 {
        self.left(count) - if count > 0 { GAP } else { 0.0 } + f32::from(INLINE)
    }

    /// Jusqu'où la bande défile.
    pub fn reach(self, count: usize) -> f32 {
        (self.length(count) - self.room).max(0.0)
    }

    /// Les cartes à construire, la bande défilée de `scrolled`.
    pub fn seen(self, scrolled: f32, count: usize) -> Range<usize> {
        let step = self.card + GAP;
        let first = ((scrolled - MARGIN - f32::from(INLINE)) / step).floor().max(0.0) as usize;
        let last = ((scrolled + self.room + MARGIN - f32::from(INLINE)) / step)
            .ceil()
            .max(0.0) as usize;
        first.min(count)..last.min(count)
    }

    /// Le défilement qui met la carte `rank` au milieu.
    pub fn centred(self, rank: usize, count: usize) -> f32 {
        (self.left(rank) - (self.room - self.card) / 2.0).clamp(0.0, self.reach(count))
    }

    /// Le pas d'une flèche : les cartes entières qui tiennent à l'écran, moins une — on garde un repère.
    pub fn stride(self) -> f32 {
        let step = self.card + GAP;
        let whole = ((self.room - 2.0 * f32::from(INLINE) + GAP) / step).floor();
        (whole - 1.0).max(1.0) * step
    }
}

/// L'épisode où ouvrir une saison : celui qu'on regarde ; sinon le premier à voir ; sinon le début.
pub fn opening_rank(mut playing: impl Iterator<Item = bool>, watched: impl Iterator<Item = bool>) -> usize {
    playing.position(|playing| playing).unwrap_or_else(|| {
        let watched: Vec<bool> = watched.collect();
        watched.iter().position(|watched| !watched).unwrap_or(0)
    })
}

/// La nuit sous le rayon : pleine derrière ce qui se lit, elle se défait en douceur dans l'image.
pub fn veil(shelf: Shelf, level: f32) -> Div {
    let words = f32::from(panel_bottom()) + shelf.height();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut gpui::Window, _: &mut gpui::App| {
        let scale = window.scale_factor();
        let snap = |y: f32| px((y * scale).round() / scale);
        const STEPS: usize = 14;
        let dark = |y: f32| shade(DARK * night(y));
        for step in 0..STEPS {
            let (from, to) = (step as f32 / STEPS as f32, (step + 1) as f32 / STEPS as f32);
            let (top, bottom) = (snap(from * RISE), snap(to * RISE));
            let slice = Bounds::new(
                point(bounds.left(), bounds.top() + top),
                size(bounds.size.width, bottom - top),
            );
            window.paint_quad(fill(slice, scrim::vertical(dark(from), dark(to))));
        }
        let rest = Bounds::from_corners(point(bounds.left(), bounds.top() + snap(RISE)), bounds.bottom_right());
        window.paint_quad(fill(rest, scrim::vertical(shade(DARK), shade(0.9))));
    };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(words + RISE))
        .opacity(level)
        .child(canvas(|_, _, _| (), paint).absolute().size_full())
}

/// La nuit au haut des mots : du blanc à 62 % s'y lit encore sur un film blanc.
const DARK: f32 = 0.76;

/// De rien à plein, sans arête.
fn night(level: f32) -> f32 {
    level * level * (3.0 - 2.0 * level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::theme::hex;
    use tentacle_gpui_kit::theme::oklch::{contrast, over};

    fn shelf(width: f32, height: f32) -> Shelf {
        Shelf::of(size(px(width), px(height)))
    }

    #[test]
    fn the_film_keeps_the_upper_half() {
        for (width, height) in [(1440.0, 900.0), (960.0, 600.0), (1728.0, 1117.0), (2560.0, 1440.0)] {
            let top = f32::from(panel_bottom()) + shelf(width, height).height();
            assert!(top <= height * 0.58, "{width} × {height} : {top}");
        }
    }

    #[test]
    fn a_card_is_always_cut_by_the_edge_so_the_rest_is_guessed() {
        for width in [960.0, 1200.0, 1440.0, 1728.0, 1920.0, 2560.0] {
            let shelf = shelf(width, 900.0);
            let cut =
                (0..30).any(|rank| shelf.left(rank) < width - 12.0 && shelf.left(rank) + shelf.card > width + 12.0);
            assert!(cut, "{width}");
        }
    }

    #[test]
    fn only_what_is_seen_is_built() {
        let shelf = shelf(1440.0, 900.0);
        assert_eq!(shelf.seen(0.0, 200).start, 0);
        assert!(shelf.seen(0.0, 200).len() <= 8);
        let far = shelf.seen(20_000.0, 200);
        assert!(far.start > 60 && far.len() <= 9, "{far:?}");
        assert_eq!(shelf.seen(0.0, 3), 0..3);
        assert_eq!(shelf.seen(0.0, 0), 0..0);
    }

    #[test]
    fn the_current_episode_stands_in_the_middle_unless_the_season_ends() {
        let shelf = shelf(1440.0, 900.0);
        assert_eq!(shelf.centred(0, 24), 0.0);
        let at = shelf.left(12) - shelf.centred(12, 24);
        assert!((at + shelf.card / 2.0 - 720.0).abs() < 0.5);
        assert_eq!(shelf.centred(23, 24), shelf.reach(24));
        assert_eq!(shelf.centred(2, 3), 0.0, "une courte saison ne défile pas");
    }

    #[test]
    fn a_season_opens_where_one_is() {
        let open = |playing: &[bool], watched: &[bool]| opening_rank(playing.iter().copied(), watched.iter().copied());
        assert_eq!(open(&[false, false, true], &[true, true, false]), 2);
        assert_eq!(open(&[false, false, false], &[true, true, false]), 2);
        assert_eq!(open(&[false, false], &[true, true]), 0);
        assert_eq!(open(&[], &[]), 0);
    }

    #[test]
    fn the_seasons_read_on_a_white_film() {
        let ground = over(shade(DARK), hex(0xFFFFFF));
        for ink in [super::super::tokens::fg(), super::super::tokens::fg_3()] {
            assert!(contrast(over(ink, ground), ground) >= 4.5);
        }
    }
}

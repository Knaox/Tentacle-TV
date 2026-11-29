//! Le DÉFILEMENT d'une piste horizontale — `useRowScroll` du web : ce qu'il reste à défiler de
//! chaque côté, la cible d'un pas de flèche, et le glissement doux qui y mène.
use std::time::Instant;

/// Un pas de flèche (`SCROLL_AMOUNT_PX`), au plus 85 % de la piste.
const SCROLL_AMOUNT: f32 = 600.0;
const SCROLL_SHARE: f32 = 0.85;
/// Sous ce reste, le bord est atteint (`scrollLeft > 8`).
const EDGE: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollSide {
    Left,
    Right,
}

/// Ce qu'il reste à défiler de chaque côté : `(à gauche, à droite)`.
pub fn scroll_edges(offset: f32, range: f32) -> (bool, bool) {
    (offset > EDGE, offset < range - EDGE)
}

/// La course de la piste AU REPOS : celle que GPUI mesure, moins ce que l'aperçu d'une carte
/// survolée lui ajoute à droite (`grown`, la place qu'il prend dans la rangée). Le web ne remesure
/// la piste qu'à son redimensionnement ou au changement de ses cartes (`useRowScroll`), jamais
/// quand un aperçu s'élargit : une rangée qui tient juste (« Reprendre » à quatre vignettes)
/// n'a donc pas de flèche au survol (F-25).
pub fn resting_range(range: f32, grown: f32) -> f32 {
    (range - grown.max(0.0)).max(0.0)
}

/// La cible d'un pas : un cran de la piste, calé sur le début d'une carte (`snap-start`), jamais
/// hors de sa course. `stride` : la largeur d'une carte et son écart (0 : pas d'accroche).
pub fn scroll_step(offset: f32, range: f32, track_width: f32, stride: f32, side: ScrollSide) -> f32 {
    let amount = SCROLL_AMOUNT.min((track_width * SCROLL_SHARE).floor());
    let target = match side {
        ScrollSide::Left => offset - amount,
        ScrollSide::Right => offset + amount,
    };
    let range = range.max(0.0);
    let snapped = if stride > 0.0 && target > 0.0 && target < range {
        (target / stride).round() * stride
    } else {
        target
    };
    snapped.clamp(0.0, range)
}

/// Un glissement en cours vers une cible.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub from: f32,
    pub to: f32,
    pub started: Instant,
}

impl Glide {
    /// La position à cet instant (le défilement doux de la référence, `motion::smooth_scroll`), et
    /// s'il est fini.
    pub fn at(&self) -> (f32, bool) {
        let (progress, done) = crate::motion::smooth_scroll_at(self.started.elapsed());
        (self.from + (self.to - self.from) * progress, done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arrow_exists_only_where_the_track_goes_on() {
        assert_eq!(scroll_edges(0.0, 1000.0), (false, true));
        assert_eq!(scroll_edges(500.0, 1000.0), (true, true));
        assert_eq!(scroll_edges(996.0, 1000.0), (true, false));
        assert_eq!(scroll_edges(0.0, 0.0), (false, false));
    }

    #[test]
    fn a_growing_preview_does_not_make_a_full_row_scroll() {
        // Quatre vignettes qui remplissent la rangée : l'aperçu survolé l'élargit de 180 à droite.
        assert_eq!(scroll_edges(0.0, resting_range(180.0, 180.0)), (false, false));
        // Une rangée qui déborde au repos garde sa flèche pendant l'aperçu.
        assert_eq!(scroll_edges(0.0, resting_range(900.0, 180.0)), (false, true));
        assert_eq!(resting_range(10.0, 40.0), 0.0);
    }

    #[test]
    fn a_step_lands_on_a_card_and_stays_in_range() {
        // Piste de 1432, cartes de 210 + 12 : 600 → 666 (trois cartes).
        assert_eq!(scroll_step(0.0, 3000.0, 1432.0, 222.0, ScrollSide::Right), 666.0);
        assert_eq!(scroll_step(666.0, 3000.0, 1432.0, 222.0, ScrollSide::Left), 0.0);
        assert_eq!(scroll_step(2800.0, 3000.0, 1432.0, 222.0, ScrollSide::Right), 3000.0);
        // Une piste étroite : 85 % de sa largeur au plus.
        assert_eq!(scroll_step(0.0, 3000.0, 400.0, 0.0, ScrollSide::Right), 340.0);
    }
}

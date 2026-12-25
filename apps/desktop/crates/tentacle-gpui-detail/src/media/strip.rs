//! UNE BANDE QUI DÉFILE de la fiche — `HorizontalScrollRow.tsx`, `episodes/SeasonTabs.tsx`,
//! `scroll/EdgeArrows.tsx`, `scroll/edgeFade.ts`, `hooks/useHorizontalScroll.ts` : là où elle
//! continue, son bord s'efface sur 64 points (le premier quart tout à fait transparent, sous la
//! flèche) et, au SURVOL de la bande, un disque de 36 porte un chevron du côté qui déborde ; un pas
//! fait 85 % de la largeur visible, en douceur. La molette VERTICALE reste à la page (F-6, écart
//! voulu : la référence reprenait `deltaY` en horizontal) ; la bande ne prend que le geste horizontal.
//!
//! GPUI n'a pas de MASQUE : chaque élément prend l'opacité moyenne du masque sur sa largeur
//! (`item_alpha`) — le fond reparaît tel quel, comme sous le masque de CEF.
use std::time::{Duration, Instant};

use gpui::{ScrollHandle, Window, point, px};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::rail::arrow;
use tentacle_gpui_kit::rail::scroll::{Glide, ScrollSide, scroll_edges};
use tentacle_gpui_kit::theme;

pub use super::strip_dress::{Field, track, wire};

/// `EDGE` : la largeur du fondu de bord.
pub const EDGE: f32 = 64.0;
/// `--reveal-ms: 150ms` : l'entrée des flèches ; la sortie en prend 65 % (`.hover-reveal`).
const REVEAL: Duration = Duration::from_millis(150);
/// `step = round(clientWidth × 0.85)`.
const STEP_SHARE: f32 = 0.85;
/// `h-9 w-9` : le disque d'une bande de pastilles (`size="sm"`).
pub(super) const DISC: f32 = 36.0;
/// Ce que `horizontal_track` pose dans la piste avant son premier élément : son repère, invisible. Oublié, chaque
/// élément prenait l'opacité de son voisin de gauche, et le premier s'éteignait dès que la bande bougeait.
pub(super) const PROBES: usize = 1;
/// Du bord de la bande au rond.
pub(super) const ASIDE: f32 = 4.0;
/// `hoverScale` et `tapScale` de `PressableGlass` : l'échelle rendue par la taille.
pub(super) const HOVER_SCALE: f32 = 1.08;
pub(super) const TAP_SCALE: f32 = 0.92;

/// L'état d'une bande : son défilement, le survol, le fondu des flèches, un pas en cours.
#[derive(Default)]
pub struct Strip {
    pub scroll: ScrollHandle,
    hovered: bool,
    reveal: Option<Tween>,
    glide: Option<Glide>,
    /// L'état peint à ce rendu (`tick`).
    shown: Option<StripFrame>,
    /// L'opacité de chaque élément de la piste, d'après sa place sous le masque des bords.
    alphas: Vec<f32>,
}

/// Où l'on en est, pour peindre : ce qui déborde, et l'avancée du fondu des flèches.
#[derive(Clone, Copy, Default)]
pub struct StripFrame {
    pub more_left: bool,
    pub more_right: bool,
    pub reveal: f32,
}

/// Un pas : 85 % de la largeur visible, borné à la course.
pub fn step_target(offset: f32, range: f32, visible: f32, side: ScrollSide) -> f32 {
    let step = (visible * STEP_SHARE).round();
    let target = match side {
        ScrollSide::Left => offset - step,
        ScrollSide::Right => offset + step,
    };
    target.clamp(0.0, range.max(0.0))
}

impl Strip {
    fn offset(&self) -> f32 {
        -f32::from(self.scroll.offset().x)
    }

    fn range(&self) -> f32 {
        f32::from(self.scroll.max_offset().x)
    }

    /// Le pointeur entre ou sort de la bande.
    pub fn set_hovered(&mut self, hovered: bool) -> bool {
        if self.hovered == hovered {
            return false;
        }
        self.hovered = hovered;
        true
    }

    /// La souris est sur l'une de ses flèches, qui couvrent la bande : pour GPUI elle n'y est plus, elle y reste
    /// pourtant — sans quoi la flèche s'en irait sous elle et reviendrait, sans fin.
    fn holds(&self, window: &Window) -> bool {
        let zone = ASIDE + DISC * HOVER_SCALE;
        arrow::hot_in(window.mouse_position(), self.scroll.bounds(), zone).is_some()
    }

    /// Un pas de flèche, en douceur (depuis la cible d'un pas déjà en route).
    pub fn step(&mut self, side: ScrollSide) {
        let offset = self.offset();
        let from = self.glide.map_or(offset, |glide| glide.to);
        let visible = f32::from(self.scroll.bounds().size.width);
        self.glide = Some(Glide {
            from: offset,
            to: step_target(from, self.range(), visible, side),
            started: Instant::now(),
        });
    }

    /// À chaque rendu de la page, avant de la peindre.
    pub fn tick(&mut self, window: &mut Window) {
        let frame = self.frame(window);
        self.shown = Some(frame);
        // Les places de l'image d'avant (GPUI ne les connaît qu'après la mise en page) ; la piste
        // bouge-t-elle, l'image suivante les reprend.
        let view = self.scroll.bounds();
        let (left, width) = (f32::from(view.origin.x), f32::from(view.size.width));
        let places = (0..self.scroll.children_count()).map(|ix| {
            let item = self.scroll.bounds_for_item(ix)?;
            let start = f32::from(item.origin.x) - left;
            Some((start, start + f32::from(item.size.width)))
        });
        self.alphas = alphas(places, width, frame);
    }

    /// L'état peint à ce rendu.
    pub fn shown(&self) -> StripFrame {
        self.shown.unwrap_or_default()
    }

    /// L'opacité du `ix`-ième élément de la piste (1 hors des bords fondus).
    pub fn alpha(&self, ix: usize) -> f32 {
        self.alphas.get(ix).copied().unwrap_or(1.0)
    }

    /// Le pas suit sa cible, le fondu avance ; une image de plus s'il bouge.
    fn frame(&mut self, window: &mut Window) -> StripFrame {
        if let Some(glide) = self.glide {
            let (position, done) = glide.at();
            self.scroll.set_offset(point(px(-position), px(0.0)));
            if done {
                self.glide = None;
            } else {
                window.request_animation_frame();
            }
        }
        let shown = self.hovered || self.reveal.is_some_and(|tween| tween.target() > 0.0) && self.holds(window);
        if shown || self.reveal.is_some() {
            let (target, duration) = if shown {
                (1.0, REVEAL)
            } else {
                (0.0, REVEAL.mul_f32(0.65))
            };
            let tween = self.reveal.get_or_insert_with(|| Tween::at(0.0));
            tween.go(target, duration, theme::ease_out_css());
        }
        let reveal = self.reveal.as_ref().map_or(0.0, |tween| {
            if tween.is_running() {
                window.request_animation_frame();
            }
            tween.value(theme::ease_out_css())
        });
        let (more_left, more_right) = scroll_edges(self.offset(), self.range());
        StripFrame {
            more_left,
            more_right,
            reveal,
        }
    }
}

/// Le masque de `edgeFade.ts` au point `x` d'une bande de `width` : transparent sur le premier
/// quart du bord (sous la flèche), puis une rampe jusqu'à 64 — seulement du côté qui continue.
pub fn mask_at(x: f32, width: f32, frame: StripFrame) -> f32 {
    let clear = (EDGE / 4.0).round();
    let ramp = |d: f32| ((d - clear) / (EDGE - clear)).clamp(0.0, 1.0);
    let mut alpha: f32 = 1.0;
    if frame.more_left {
        alpha = alpha.min(ramp(x));
    }
    if frame.more_right {
        alpha = alpha.min(ramp(width - x));
    }
    alpha
}

/// Ce qu'on voit de chaque élément, d'après la place des enfants de la piste ; son repère n'en est pas un.
fn alphas(children: impl Iterator<Item = Option<(f32, f32)>>, width: f32, frame: StripFrame) -> Vec<f32> {
    let alpha = |place: Option<(f32, f32)>| place.map_or(1.0, |(start, end)| item_alpha(start, end, width, frame));
    children.skip(PROBES).map(alpha).collect()
}

/// GPUI n'a pas de MASQUE : un élément prend l'opacité MOYENNE du masque sur sa largeur — le fond de
/// la page reste celui de la page (un dégradé à sa couleur posait un pavé sombre sur la lueur).
pub fn item_alpha(start: f32, end: f32, width: f32, frame: StripFrame) -> f32 {
    if !frame.more_left && !frame.more_right || end <= start {
        return 1.0;
    }
    const SAMPLES: usize = 12;
    let sum: f32 = (0..SAMPLES)
        .map(|k| mask_at(start + (end - start) * (k as f32 + 0.5) / SAMPLES as f32, width, frame))
        .sum();
    sum / SAMPLES as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_bord_fondu_efface_ce_qui_deborde_et_rien_d_autre() {
        let both = StripFrame {
            more_left: true,
            more_right: true,
            reveal: 0.0,
        };
        assert_eq!(mask_at(8.0, 1000.0, both), 0.0);
        assert_eq!(mask_at(500.0, 1000.0, both), 1.0);
        assert_eq!(mask_at(40.0, 1000.0, both), 0.5);
        let none = StripFrame::default();
        assert_eq!(item_alpha(-50.0, 10.0, 1000.0, none), 1.0);
        // Une carte de 112 qui dépasse de 12 du bord droit : à moitié effacée.
        let a = item_alpha(900.0, 1012.0, 1000.0, both);
        assert!((a - 0.536).abs() < 0.01, "{a}");
    }

    #[test]
    fn the_first_picture_does_not_vanish_when_the_strip_moves() {
        let frame = StripFrame {
            more_left: true,
            more_right: true,
            reveal: 1.0,
        };
        // La piste défilée de 30 points : son repère, puis deux images.
        let children = [Some((-30.0, -29.0)), Some((-30.0, 489.0)), Some((503.0, 1022.0))];
        let seen = alphas(children.into_iter(), 800.0, frame);
        assert_eq!(seen.len(), 2);
        assert!(seen[0] > 0.8, "la première, presque entière : {}", seen[0]);
    }

    #[test]
    fn a_step_is_85_percent_of_the_visible_strip_within_range() {
        assert_eq!(step_target(0.0, 2000.0, 1000.0, ScrollSide::Right), 850.0);
        assert_eq!(step_target(850.0, 2000.0, 1000.0, ScrollSide::Left), 0.0);
        assert_eq!(step_target(1800.0, 2000.0, 1000.0, ScrollSide::Right), 2000.0);
        assert_eq!(step_target(0.0, 0.0, 1000.0, ScrollSide::Right), 0.0);
    }
}

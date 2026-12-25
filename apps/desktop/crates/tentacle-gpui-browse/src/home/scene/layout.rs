//! LES MESURES de la scène, toutes PURES : la bande tient d'abord, entière, puis les boutons, puis les
//! mots — c'est le résumé qui cède dans une petite fenêtre, puis une ligne du titre.
//!
//! La bande suit la taille des cartes (Apparence) : c'est la première chose qu'on voit de l'accueil.
use tentacle_gpui_kit::cards::{CardSize, density};

/// L'écart de deux vignettes.
pub const STRIP_GAP: f32 = 12.0;
/// Une vignette n'est jamais plus large (`.stl`, `max-width`).
const THUMB_MAX: f32 = 236.0;
/// Les vignettes d'une fenêtre ordinaire ; une très large en montre plus.
const THUMBS: usize = 5;
/// Sous l'image d'une vignette : l'écart, le ruban, l'écart, les mots.
pub const THUMB_FOOT: f32 = 11.0 + 6.0 + 7.0 + 20.0;
/// La place de l'anneau de la vignette choisie, tout autour.
pub const RING: f32 = 6.0;
/// Une ligne du résumé.
pub const LINE: f32 = 25.0;
/// En deçà, la scène ne rapetisse plus : la page défile.
const LOWEST: f32 = 520.0;

/// Les mesures d'une scène de cette taille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub height: f32,
    /// La largeur d'une vignette ; 0 sans bande.
    pub thumb: f32,
    /// Combien tiennent à la fois.
    pub visible: usize,
    /// L'écart au-dessus de la bande, et le pied de la scène.
    pub strip_top: f32,
    pub foot: f32,
    pub title_lines: usize,
    /// Les lignes du résumé ; 0 : pas de place.
    pub overview_lines: usize,
}

/// `content` : la largeur utile (gouttières retranchées) ; `height` : celle de la page ; `line` : la
/// hauteur d'une ligne du titre ; `thumbs` : les vignettes à montrer.
pub fn layout(content: f32, height: f32, line: f32, thumbs: usize) -> Layout {
    layout_at(density::current(), content, height, line, thumbs)
}

/// La même, à une taille de cartes donnée. PUR.
fn layout_at(size: CardSize, content: f32, height: f32, line: f32, thumbs: usize) -> Layout {
    let height = height.max(LOWEST);
    let low = height < 700.0;
    let (strip_top, foot) = if low { (24.0, 20.0) } else { (34.0, 30.0) };
    let room = ((content + STRIP_GAP) / (THUMB_MAX + STRIP_GAP)).floor() as usize;
    let normal = room.max(THUMBS).min(thumbs);
    let across = size.columns(normal);
    let visible = across.min(thumbs);
    let thumb = if visible == 0 {
        0.0
    } else {
        let gaps = STRIP_GAP * (across - 1) as f32;
        ((content - gaps) / across as f32).min(size.scaled(THUMB_MAX))
    };
    let strip = if visible == 0 {
        0.0
    } else {
        strip_top + thumb * 9.0 / 16.0 + THUMB_FOOT
    };
    // Le haut reste à l'image ; les boutons et la ligne de faits sont toujours là.
    let (sky, buttons, facts) = (56.0, 22.0 + 52.0, 16.0 + 24.0);
    let words = height - sky - buttons - facts - strip - foot;
    let title_lines = if words - 2.0 * line >= 12.0 + LINE { 2 } else { 1 };
    let left = words - title_lines as f32 * line - 12.0;
    let overview_lines = ((left / LINE).floor().max(0.0) as usize).min(3);
    Layout {
        height,
        thumb,
        visible,
        strip_top,
        foot,
        title_lines,
        overview_lines,
    }
}

impl Layout {
    /// Le haut de la rangée de boutons, dans la scène : les mots finissent là.
    pub fn buttons_top(&self) -> f32 {
        let strip = if self.visible == 0 {
            0.0
        } else {
            self.strip_top + self.thumb * 9.0 / 16.0 + THUMB_FOOT
        };
        self.height - self.foot - strip - 52.0 - 22.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout ce que la scène pose, du ciel au pied.
    fn used(at: &Layout, line: f32) -> f32 {
        let strip = at.strip_top + at.thumb * 9.0 / 16.0 + THUMB_FOOT;
        let overview = if at.overview_lines == 0 {
            0.0
        } else {
            12.0 + at.overview_lines as f32 * LINE
        };
        at.title_lines as f32 * line + 40.0 + overview + 74.0 + strip + at.foot
    }

    #[test]
    fn the_reference_window_gives_the_reference_strip() {
        let at = layout(1140.0, 900.0, 135.0, 5);
        assert!((at.thumb - 218.4).abs() < 0.1, "{at:?}");
        assert_eq!((at.visible, at.title_lines, at.height), (5, 2, 900.0));
    }

    #[test]
    fn the_strip_is_whole_in_the_smallest_window() {
        // 960 × 600, colonne repliée : la maquette coupait la bande.
        let line = 91.0;
        for thumbs in [1, 2, 5, 12] {
            let at = layout(812.0, 600.0, line, thumbs);
            assert_eq!(at.height, 600.0);
            assert!(used(&at, line) <= 600.0, "{thumbs} : {at:?}");
            assert!(at.overview_lines >= 1);
        }
    }

    #[test]
    fn one_title_to_resume_is_one_card_not_a_banner() {
        assert_eq!(layout(1140.0, 900.0, 135.0, 1).thumb, 236.0);
        let none = layout(1140.0, 900.0, 135.0, 0);
        assert_eq!((none.thumb, none.visible), (0.0, 0));
    }

    #[test]
    fn the_strip_follows_the_card_size_and_the_scene_still_holds() {
        for (content, height, line) in [(812.0, 600.0, 91.0), (1140.0, 900.0, 135.0), (3500.0, 2100.0, 200.0)] {
            for thumbs in 1..=12 {
                let [small, medium, large] = [CardSize::Small, CardSize::Medium, CardSize::Large]
                    .map(|size| layout_at(size, content, height, line, thumbs));
                assert!(
                    small.thumb * 1.1 < medium.thumb && medium.thumb * 1.1 < large.thumb,
                    "{content}, {thumbs} : {}, {}, {}",
                    small.thumb,
                    medium.thumb,
                    large.thumb
                );
                assert!(used(&large, line) <= height, "{content}, {thumbs} : {large:?}");
                assert_eq!(medium, layout(content, height, line, thumbs));
            }
        }
    }

    #[test]
    fn a_wide_window_shows_more_of_them() {
        assert_eq!(layout(2300.0, 1200.0, 160.0, 12).visible, 9);
        assert_eq!(layout(1140.0, 900.0, 135.0, 12).visible, 5);
    }
}

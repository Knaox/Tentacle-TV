//! La FORME d'une case de grille : son cadre (affiche 2:3, vignette 16:9, logo carré, rond d'une
//! personne), sa largeur quand ses colonnes remplissent le bloc, son rayon.
use tentacle_client::{ViewGridItem, ViewGridLayout};
use tentacle_gpui_kit::cards::{CardSize, density};
use tentacle_gpui_kit::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardShape {
    Poster,
    Landscape,
    Square,
    Round,
}

impl CardShape {
    pub fn of(layout: ViewGridLayout) -> Self {
        match layout {
            ViewGridLayout::Poster => Self::Poster,
            ViewGridLayout::Landscape => Self::Landscape,
            ViewGridLayout::Square => Self::Square,
            ViewGridLayout::Round => Self::Round,
        }
    }

    /// La largeur et la hauteur du cadre.
    pub fn frame(self) -> (f32, f32) {
        match self {
            Self::Poster => (182.0, 273.0),
            Self::Landscape => (320.0, 180.0),
            // `w-[88px] aspect-square` : le logo d'une plateforme (`BrowseShortcuts` de la référence).
            Self::Square => (88.0, 88.0),
            // Une personne de la recherche (`PeopleRow` de la référence) : un rond de 168 points.
            Self::Round => (168.0, 168.0),
        }
    }

    /// La taille de cartes qui vaut pour cette forme : celle du réglage pour une affiche ou une vignette ; un logo,
    /// une personne gardent la leur.
    fn size(self) -> CardSize {
        match self {
            Self::Poster | Self::Landscape => density::current(),
            Self::Square | Self::Round => CardSize::Medium,
        }
    }

    /// La largeur d'une case quand ses colonnes REMPLISSENT `width` (un rond garde sa taille) :
    /// autant de colonnes que la largeur de repos en laisse tenir, au demi-point inférieur.
    pub fn fitted(self, width: f32) -> Option<f32> {
        self.fitted_at(self.size(), width)
    }

    /// La même, à une taille de cartes donnée. PUR.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn fitted_at(self, size: CardSize, width: f32) -> Option<f32> {
        if self == Self::Round {
            return None;
        }
        let (rest, _) = self.frame();
        let gap = super::grid::GAP;
        let normal = ((width + gap) / (rest + gap)).floor().max(1.0) as usize;
        let columns = size.columns(normal) as f32;
        Some(((width - (columns - 1.0) * gap) / columns * 2.0).floor() / 2.0)
    }

    /// Le cadre à cette largeur (ses proportions gardées).
    pub(super) fn sized(self, fitted: Option<f32>) -> (f32, f32) {
        let (width, height) = self.frame();
        match fitted {
            Some(fitted) => (fitted, (fitted * height / width).round()),
            // Une rangée : la carte garde ses proportions à la taille du réglage.
            None => {
                let scaled = self.size().scaled(width);
                (scaled, (scaled * height / width).round())
            }
        }
    }

    pub(super) fn radius(self) -> gpui::Pixels {
        match self {
            Self::Round => theme::RADIUS_PILL,
            // `rounded-2xl` de Tailwind : 16 points.
            Self::Square => theme::RADIUS_XL,
            _ => gpui::px(14.0),
        }
    }
}

/// La hauteur d'une affiche et de sa légende, sans la dessiner : la cale d'une case hors de la fenêtre. Rien pour une
/// case dont la légende n'a pas une hauteur sue d'avance (des logos, une progression, un rond). PUR.
#[allow(clippy::cast_precision_loss)]
pub fn card_height(item: &ViewGridItem, shape: CardShape, frame: f32) -> Option<f32> {
    let known = matches!(shape, CardShape::Poster | CardShape::Landscape);
    if !known || !item.logos.is_empty() || item.progress.is_some() {
        return None;
    }
    let subtitle = if item.subtitle.is_some() { 20.0 } else { 0.0 };
    Some(frame + 10.0 + 20.0 + subtitle + item.lines.len() as f32 * 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_of_an_extension_follows_the_card_size() {
        for width in [652.0, 1140.0, 1620.0, 3500.0] {
            let at = |size| CardShape::Poster.fitted_at(size, width).expect("une affiche");
            let [small, medium, large] = [CardSize::Small, CardSize::Medium, CardSize::Large].map(at);
            assert!(
                small * 1.16 < medium && medium * 1.16 < large,
                "{width} : {small}, {medium}, {large}"
            );
        }
        assert_eq!(CardShape::Round.fitted_at(CardSize::Large, 1140.0), None);
        assert_eq!(CardShape::Square.size(), CardSize::Medium);
    }
}

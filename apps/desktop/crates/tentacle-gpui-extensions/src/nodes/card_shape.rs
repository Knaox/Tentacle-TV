//! La FORME d'une case de grille : son cadre (affiche 2:3, vignette 16:9, logo carré, rond d'une
//! personne), sa largeur quand ses colonnes remplissent le bloc, son rayon.
use tentacle_client::{ViewGridItem, ViewGridLayout};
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

    /// La largeur d'une case quand ses colonnes REMPLISSENT `width` (un rond garde sa taille) :
    /// autant de colonnes que la largeur de repos en laisse tenir, au demi-point inférieur.
    pub fn fitted(self, width: f32) -> Option<f32> {
        if self == Self::Round {
            return None;
        }
        let (rest, _) = self.frame();
        let gap = super::grid::GAP;
        let columns = ((width + gap) / (rest + gap)).floor().max(1.0);
        Some(((width - (columns - 1.0) * gap) / columns * 2.0).floor() / 2.0)
    }

    /// Le cadre à cette largeur (ses proportions gardées).
    pub(super) fn sized(self, fitted: Option<f32>) -> (f32, f32) {
        let (width, height) = self.frame();
        match fitted {
            Some(fitted) => (fitted, (fitted * height / width).round()),
            None => (width, height),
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
pub(super) fn card_height(item: &ViewGridItem, shape: CardShape, frame: f32) -> Option<f32> {
    let known = matches!(shape, CardShape::Poster | CardShape::Landscape);
    if !known || !item.logos.is_empty() || item.progress.is_some() {
        return None;
    }
    let subtitle = if item.subtitle.is_some() { 20.0 } else { 0.0 };
    Some(frame + 9.0 + 20.0 + subtitle + item.lines.len() as f32 * 18.0)
}

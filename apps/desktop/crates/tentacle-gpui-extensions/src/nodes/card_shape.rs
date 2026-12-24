//! La FORME d'une case de grille : son cadre (affiche 2:3, vignette 16:9, logo carré, rond d'une
//! personne), sa largeur quand ses colonnes remplissent le bloc, son rayon.
use tentacle_client::ViewGridLayout;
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
            Self::Poster => (168.0, 252.0),
            Self::Landscape => (300.0, 168.75),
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
            // Les affiches de la refonte.
            _ => px(14.0),
        }
    }
}

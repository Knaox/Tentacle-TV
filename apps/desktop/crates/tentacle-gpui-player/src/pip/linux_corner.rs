//! Le COIN qui tient la carte du PiP de Linux : celui du bord qu'elle tient sur chaque axe
//! (`docked::Place::held`). Ses bords d'en face se tirent.

use super::super::resize::Grips;

/// Le coin qui tient la carte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    pub(super) fn right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    pub(super) fn bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }

    /// Les bords libres d'une fenêtre tenue par ce coin.
    pub fn grips(self) -> Grips {
        Grips::facing(self.right(), self.bottom())
    }

    pub(super) fn of(right: bool, bottom: bool) -> Self {
        match (right, bottom) {
            (false, false) => Self::TopLeft,
            (true, false) => Self::TopRight,
            (false, true) => Self::BottomLeft,
            (true, true) => Self::BottomRight,
        }
    }
}

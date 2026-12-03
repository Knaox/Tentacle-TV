//! Le COIN qui tient la fenêtre PiP de Linux : celui de l'écran où le compositeur la pose
//! (flottante, `layer-shell`), ou le coin de la zone le plus proche de la carte (ancrée). Ses bords
//! d'en face se tirent ; flottante, un glisser franc vise un autre coin.

use gpui::layer_shell::Anchor;

use super::super::resize::Grips;
use super::super::rules::{self, Box2};

/// Le coin de l'écran où la fenêtre est posée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    pub fn anchor(self) -> Anchor {
        match self {
            Self::TopLeft => Anchor::TOP | Anchor::LEFT,
            Self::TopRight => Anchor::TOP | Anchor::RIGHT,
            Self::BottomLeft => Anchor::BOTTOM | Anchor::LEFT,
            Self::BottomRight => Anchor::BOTTOM | Anchor::RIGHT,
        }
    }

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

    /// Le coin visé par un glisser de `(dx, dy)` points depuis ce coin, dans `area` : le centre de
    /// la fenêtre, déplacé d'autant, choisit sa moitié d'écran sur chaque axe.
    pub fn after_drag(self, dx: f64, dy: f64, window: (f64, f64), area: &Box2) -> Self {
        let (w, h) = window;
        let cx = if self.right() {
            area.width - rules::MARGIN - w / 2.0
        } else {
            rules::MARGIN + w / 2.0
        } + dx;
        let cy = if self.bottom() {
            area.height - rules::MARGIN - h / 2.0
        } else {
            rules::MARGIN + h / 2.0
        } + dy;
        Self::of(cx > area.width / 2.0, cy > area.height / 2.0)
    }
}

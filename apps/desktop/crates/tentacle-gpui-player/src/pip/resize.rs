//! Le TIRAGE d'un bord ou d'un coin de la fenêtre PiP — règles pures, communes aux trois systèmes :
//! le bord saisi, la taille demandée par la main, le ratio de l'image gardé, les bornes
//! (`rules::WidthLimits`), le coin d'en face immobile. Linux les applique lui-même (une fenêtre en
//! superposition n'a aucun bord du compositeur : `view_pull.rs`, `video/pip_linux.rs`), Windows
//! dans sa garde `WM_SIZING` (`windows_hooks.rs`) ; macOS tire ses bords natifs, bornés et au
//! ratio par AppKit, d'après les mêmes bornes (`macos_window.rs`).

use super::rules::{Box2, WidthLimits, js_round, safe_aspect};

/// Le bord ou le coin saisi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// La dimension qui MÈNE un tirage : l'autre suit le ratio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    Width,
    Height,
    /// Un coin : la plus grande des deux demandes (la fenêtre rejoint toujours la main sur un axe,
    /// sans saut quand la main change de direction).
    Larger,
}

impl Grip {
    pub fn left(self) -> bool {
        matches!(self, Self::Left | Self::TopLeft | Self::BottomLeft)
    }

    pub fn right(self) -> bool {
        matches!(self, Self::Right | Self::TopRight | Self::BottomRight)
    }

    pub fn top(self) -> bool {
        matches!(self, Self::Top | Self::TopLeft | Self::TopRight)
    }

    pub fn bottom(self) -> bool {
        matches!(self, Self::Bottom | Self::BottomLeft | Self::BottomRight)
    }

    pub fn lead(self) -> Lead {
        match self {
            Self::Left | Self::Right => Lead::Width,
            Self::Top | Self::Bottom => Lead::Height,
            _ => Lead::Larger,
        }
    }

    fn of(left: bool, right: bool, top: bool, bottom: bool) -> Option<Self> {
        Some(match (left, right, top, bottom) {
            (true, _, true, _) => Self::TopLeft,
            (true, _, _, true) => Self::BottomLeft,
            (_, true, true, _) => Self::TopRight,
            (_, true, _, true) => Self::BottomRight,
            (true, ..) => Self::Left,
            (_, true, ..) => Self::Right,
            (_, _, true, _) => Self::Top,
            (_, _, _, true) => Self::Bottom,
            _ => return None,
        })
    }
}

/// Les bords que l'on peut saisir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grips {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Grips {
    /// Une fenêtre TENUE par un coin (Linux : le compositeur la pose là) — seuls les deux bords
    /// d'en face bougent, et leur coin.
    pub fn facing(pinned_right: bool, pinned_bottom: bool) -> Self {
        Self {
            left: pinned_right,
            right: !pinned_right,
            top: pinned_bottom,
            bottom: !pinned_bottom,
        }
    }

    pub fn any(&self) -> bool {
        self.left || self.right || self.top || self.bottom
    }

    /// Le coin libre, s'il y en a un (deux bords libres qui se touchent).
    pub fn corner(&self) -> Option<Grip> {
        let grip = Grip::of(self.left, self.right && !self.left, self.top, self.bottom && !self.top)?;
        (grip.lead() == Lead::Larger).then_some(grip)
    }

    /// Le bord sous `point` (repère de la fenêtre, de taille `window`) : une bande de `band` points
    /// le long de chaque bord libre ; sur une bande, à moins de `reach` d'un coin libre, le coin.
    pub fn at(&self, point: (f64, f64), window: (f64, f64), band: f64, reach: f64) -> Option<Grip> {
        let ((x, y), (w, h)) = (point, window);
        if x < 0.0 || y < 0.0 || x > w || y > h {
            return None;
        }
        let (near_l, near_r) = (self.left && x < band, self.right && x >= w - band);
        let (near_t, near_b) = (self.top && y < band, self.bottom && y >= h - band);
        if !(near_l || near_r || near_t || near_b) {
            return None;
        }
        let (on_x, on_y) = (near_l || near_r, near_t || near_b);
        Grip::of(
            near_l || (self.left && on_y && x < reach),
            near_r || (self.right && on_y && x >= w - reach),
            near_t || (self.top && on_x && y < reach),
            near_b || (self.bottom && on_x && y >= h - reach),
        )
    }
}

/// La taille de VIDÉO d'un tirage : la dimension qui mène vient de la main (`proposed`, largeur et
/// hauteur demandées), l'autre suit le ratio ; bornée, au point près.
pub fn pulled_size(lead: Lead, proposed: (f64, f64), aspect: f64, limits: WidthLimits) -> (f64, f64) {
    let aspect = safe_aspect(aspect);
    let width = match lead {
        Lead::Width => proposed.0,
        Lead::Height => proposed.1 * aspect,
        Lead::Larger => proposed.0.max(proposed.1 * aspect),
    };
    let width = js_round(limits.clamp(width));
    (width, js_round(width / aspect))
}

/// Le cadre d'un tirage mené par le système (`WM_SIZING`) : `proposed` est le cadre que la main
/// demande ; le bord saisi mène, le ratio et les bornes sont tenus, le bord d'en face ne bouge pas
/// (un bord latéral tiré : le haut reste ; le haut ou le bas : la gauche reste).
pub fn pulled_box(grip: Grip, proposed: &Box2, aspect: f64, limits: WidthLimits) -> Box2 {
    let (width, height) = pulled_size(grip.lead(), (proposed.width, proposed.height), aspect, limits);
    Box2 {
        x: if grip.left() {
            proposed.x + proposed.width - width
        } else {
            proposed.x
        },
        y: if grip.top() {
            proposed.y + proposed.height - height
        } else {
            proposed.y
        },
        width,
        height,
    }
}

/// Un tirage en cours sur une fenêtre TENUE par le coin d'en face (Linux). La main est suivie par
/// sa distance au bord IMMOBILE : la position du pointeur est relative à la fenêtre, qui grandit
/// sous lui vers le haut et la gauche — sa distance au bord tenu, elle, ne dépend pas de la taille
/// du moment (une main immobile ne demande rien de plus, quel que soit le retard du compositeur).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub grip: Grip,
    /// La distance de la main aux bords saisis, à l'appui.
    grab: (f64, f64),
}

impl Pull {
    /// L'appui en `point` (repère de la fenêtre, de taille `window`) sur `grip`.
    pub fn start(grip: Grip, point: (f64, f64), window: (f64, f64)) -> Self {
        let along = |near: bool, far: bool, at: f64, size: f64| {
            if near {
                at
            } else if far {
                size - at
            } else {
                0.0
            }
        };
        Self {
            grip,
            grab: (
                along(grip.left(), grip.right(), point.0, window.0),
                along(grip.top(), grip.bottom(), point.1, window.1),
            ),
        }
    }

    /// La taille de FENÊTRE que la main demande, pointeur en `point` dans la fenêtre de taille
    /// `window` (un axe sans bord saisi garde sa taille : c'est le ratio qui le mènera).
    pub fn proposed(&self, point: (f64, f64), window: (f64, f64)) -> (f64, f64) {
        let along = |near: bool, far: bool, at: f64, size: f64, grab: f64| {
            if near {
                size - at + grab
            } else if far {
                at + grab
            } else {
                size
            }
        };
        (
            along(self.grip.left(), self.grip.right(), point.0, window.0, self.grab.0),
            along(self.grip.top(), self.grip.bottom(), point.1, window.1, self.grab.1),
        )
    }
}

#[cfg(test)]
#[path = "resize_tests.rs"]
mod tests;

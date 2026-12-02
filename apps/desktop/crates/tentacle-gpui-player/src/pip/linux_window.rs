//! La fenêtre PiP de Linux (Wayland) : une fenêtre GPUI en SUPERPOSITION (`zwlr_layer_shell_v1`,
//! couche « overlay » : au-dessus de tout, plein écran compris), posée dans un coin de l'écran par
//! le compositeur, à la marge du bord ; `view.rs` y dessine le cadre et les boutons, la vidéo y est
//! PRÊTÉE dessous (`video/surface/linux_wayland/lend.rs`). Un client Wayland ne place pas ses
//! fenêtres et GPUI ne change ni l'ancre ni les marges d'une fenêtre née : ni ancrage à
//! l'application (on ignore où elle est), ni glisser libre — un glisser franc vers un autre coin
//! ROUVRE la fenêtre là (`video/pip_linux.rs`), la vidéo passant de l'une à l'autre. La taille
//! (molette) se change sur place. Décision de Damien du 02/12/2026 : la superposition.

use std::cell::Cell;
use std::ffi::c_void;

use gpui::layer_shell::Anchor;

use super::geometry::PipFrame;
use super::rules::{self, Box2};
use crate::contract::PipMode;
use crate::video::surface::{PipHost, RectPt, WindowAnchor};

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

    fn right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    fn bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }

    fn of(right: bool, bottom: bool) -> Self {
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

/// La taille de la FENÊTRE (la vidéo et son cadre) pour une vidéo demandée, bornée par l'écran.
pub fn window_size(video: (f64, f64), aspect: f64, area: &Box2) -> (f64, f64) {
    let (w, h) = rules::window_size(video.0, video.1, aspect, area, rules::MAX_SHARE_FLOATING);
    let inset = PipFrame::of_platform().inset();
    (w + 2.0 * inset, h + 2.0 * inset)
}

pub struct PipWindow {
    /// Stable (en boîte) : la surface vidéo prêtée en garde l'adresse.
    host: Box<PipHost>,
    corner: Corner,
    aspect: f64,
    area: Box2,
    /// La taille de la fenêtre, en points.
    size: Cell<(f64, f64)>,
}

impl PipWindow {
    /// Fait de la fenêtre GPUI de `anchor` (née en superposition au coin `corner`, à la taille
    /// `size`) la fenêtre PiP.
    pub fn adopt(anchor: &WindowAnchor, corner: Corner, size: (f64, f64), aspect: f64, area: Box2) -> Self {
        let host = Box::new(PipHost {
            surface: anchor.surface(),
            scale: anchor.scale(),
            picture: Cell::new(RectPt::default()),
        });
        let pip = Self {
            host,
            corner,
            aspect,
            area,
            size: Cell::new(size),
        };
        pip.place_picture();
        pip
    }

    /// L'image occupe la fenêtre moins son cadre.
    fn place_picture(&self) {
        let (w, h) = self.size.get();
        let inset = PipFrame::of_platform().inset();
        self.host.picture.set(RectPt {
            x: inset,
            y: inset,
            width: (w - 2.0 * inset).max(1.0),
            height: (h - 2.0 * inset).max(1.0),
        });
    }

    /// Le cadre de la fenêtre, repère de l'écran (place supposée : son coin, à la marge).
    pub fn current(&self) -> Box2 {
        let (w, h) = self.size.get();
        let a = &self.area;
        Box2 {
            x: if self.corner.right() {
                a.x + a.width - w - rules::MARGIN
            } else {
                a.x + rules::MARGIN
            },
            y: if self.corner.bottom() {
                a.y + a.height - h - rules::MARGIN
            } else {
                a.y + rules::MARGIN
            },
            width: w,
            height: h,
        }
    }

    /// La taille posée (une fenêtre en superposition ne se déplace pas : seule la taille compte).
    pub fn place(&self, b: &Box2) {
        self.size.set((b.width, b.height));
        self.place_picture();
    }

    /// La taille de la VIDÉO en ce moment.
    pub fn video_size(&self) -> (f64, f64) {
        let p = self.host.picture.get();
        (p.width, p.height)
    }

    /// Toujours flottante : l'ancrage à l'application est impossible sous Wayland.
    pub fn mode(&self) -> PipMode {
        PipMode::Floating
    }

    pub fn corner(&self) -> Corner {
        self.corner
    }

    pub fn area(&self) -> Box2 {
        self.area
    }

    pub fn size(&self) -> (f64, f64) {
        self.size.get()
    }

    /// Bancs : le cadre de la fenêtre à l'écran (x, y, largeur, hauteur ; points, haut à gauche).
    pub fn frame(&self) -> (f64, f64, f64, f64) {
        let b = self.current();
        (b.x, b.y, b.width, b.height)
    }

    /// La fenêtre qui reçoit la vidéo prêtée (son `PipHost`).
    pub fn host(&self) -> *const c_void {
        (&*self.host as *const PipHost).cast()
    }

    /// Une autre taille (molette) : la place VISÉE, dans son coin.
    pub fn retarget(&mut self, _mode: PipMode, video: (f64, f64)) -> Box2 {
        let (w, h) = window_size(video, self.aspect, &self.area);
        let mut target = self.current();
        target.width = w;
        target.height = h;
        target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Box2 = Box2 {
        x: 0.0,
        y: 0.0,
        width: 2560.0,
        height: 1440.0,
    };

    #[test]
    fn un_petit_glisser_garde_le_coin_un_grand_en_change() {
        let window = (500.0, 300.0);
        let c = Corner::BottomRight;
        assert_eq!(c.after_drag(-80.0, -40.0, window, &SCREEN), Corner::BottomRight);
        assert_eq!(c.after_drag(-1500.0, 0.0, window, &SCREEN), Corner::BottomLeft);
        assert_eq!(c.after_drag(0.0, -900.0, window, &SCREEN), Corner::TopRight);
        assert_eq!(c.after_drag(-1500.0, -900.0, window, &SCREEN), Corner::TopLeft);
        assert_eq!(
            Corner::TopLeft.after_drag(1500.0, 900.0, window, &SCREEN),
            Corner::BottomRight
        );
    }

    #[test]
    fn la_fenetre_est_la_video_et_son_cadre() {
        let (w, h) = window_size((640.0, 360.0), 16.0 / 9.0, &SCREEN);
        let inset = PipFrame::of_platform().inset();
        assert_eq!((w - 2.0 * inset, h - 2.0 * inset), (640.0, 360.0));
    }
}

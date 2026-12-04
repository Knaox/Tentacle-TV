//! La fenêtre PiP de Linux (Wayland) : une fenêtre GPUI en SUPERPOSITION (`zwlr_layer_shell_v1`,
//! couche « overlay » : au-dessus de tout, plein écran compris), posée dans un coin de l'écran par
//! le compositeur, à la marge du bord ; `view.rs` y dessine le cadre et les boutons, la vidéo y est
//! PRÊTÉE dessous (`video/surface/linux_wayland/lend.rs`). Un client Wayland ne place pas ses
//! fenêtres et GPUI ne change ni l'ancre ni les marges d'une fenêtre née : ni ancrage à
//! l'application (on ignore où elle est), ni glisser libre — un glisser franc vers un autre coin
//! ROUVRE la fenêtre là (`video/pip_linux.rs`), la vidéo passant de l'une à l'autre. La taille
//! (molette, bord tiré) se change sur place : le coin tenu par le compositeur ne bouge pas, les
//! deux bords d'en face se tirent (`resize.rs`). Deux tailles : celle DEMANDÉE (les gestes partent
//! d'elle) et celle que la fenêtre A prise (son tampon, au tour suivant) — l'image suit la
//! seconde, jamais en avance sur son cadre. Décision de Damien du 02/12/2026 : la superposition.
//!
//! Depuis le 04/12/2026 c'est le mode FLOTTANT ; le défaut est le mode ANCRÉ (`linux_docked.rs`) :
//! une carte DANS la fenêtre de l'application, qui la suit et s'y déplace — la même `PipWindow`,
//! dont le cadre est alors celui de la carte dans la fenêtre (`origin`), plus celui d'une fenêtre.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;

use super::docked::Spot;
use super::flight::Perch;
use super::geometry::PipFrame;
use super::linux_flight::{Flight, Swap};
use super::resize::{self, Lead};
use super::rules::{self, Box2, WidthLimits};
use crate::contract::PipMode;
use crate::video::surface::{PipHost, RectPt, WindowAnchor};

/// Le coin qui tient la fenêtre, et ce qu'un glisser en fait.
#[path = "linux_corner.rs"]
mod corner;
pub use corner::Corner;

/// La taille de la FENÊTRE (la vidéo et son cadre) pour une vidéo demandée, bornée par l'écran.
pub fn window_size(video: (f64, f64), aspect: f64, area: &Box2) -> (f64, f64) {
    let (w, h) = rules::window_size(video.0, video.1, aspect, area, rules::MAX_SHARE_FLOATING);
    let inset = PipFrame::of_platform().inset();
    (w + 2.0 * inset, h + 2.0 * inset)
}

/// Le PiP ancré dans la fenêtre de l'application.
#[path = "linux_docked.rs"]
mod docked_card;

pub struct PipWindow {
    /// Stable (en boîte) : la surface vidéo prêtée en garde l'adresse.
    host: Box<PipHost>,
    corner: Corner,
    aspect: f64,
    /// L'écran de la fenêtre (affiné quand le compositeur dit où elle est).
    area: Cell<Box2>,
    /// La taille DEMANDÉE, en points : les gestes partent d'elle.
    size: Cell<(f64, f64)>,
    /// La taille que la fenêtre A prise (celle de son tampon) : l'image la suit.
    shown: Cell<(f64, f64)>,
    /// Ancrée : `area` est la zone de la page (repère de la fenêtre de l'application), `origin` le
    /// coin haut-gauche de la carte dans cette fenêtre, `spot` sa place retenue.
    docked: bool,
    origin: Cell<(f64, f64)>,
    spot: Cell<Spot>,
    /// La largeur de vidéo VOULUE (le dernier geste) : une fenêtre rétrécie borne la carte, la
    /// même fenêtre regrandie la lui rend.
    wish: Cell<f64>,
    /// L'envol en cours de l'image (entrée, retour au lecteur) : `linux_flight.rs`.
    pub(crate) flight: RefCell<Option<Flight>>,
    /// Le glissement en cours de la TAILLE (un cran de molette) : `video/pip_glide.rs`.
    pub(crate) glide: RefCell<Option<Flight>>,
    /// L'échange de tampon en attente, et la largeur (pixels) à laquelle mpv dit rendre.
    pub(crate) swap: Cell<Option<Swap>>,
    pub(crate) output: Cell<Option<u32>>,
}

impl PipWindow {
    /// Fait de la fenêtre GPUI de `anchor` (née en superposition au coin `corner`, à la taille
    /// `size`) la fenêtre PiP. `scale` : l'échelle de la fenêtre de l'application — une fenêtre
    /// naît à l'échelle 1, la sienne ne lui est dite qu'après (la vidéo serait rendue à moitié
    /// de sa définition sur un écran à l'échelle 2).
    pub fn adopt(anchor: &WindowAnchor, corner: Corner, size: (f64, f64), aspect: f64, area: Box2, scale: f64) -> Self {
        let host = Box::new(PipHost {
            surface: anchor.surface(),
            scale: Cell::new(anchor.scale().max(scale)),
            picture: Cell::new(RectPt::default()),
            above: false,
        });
        let pip = Self {
            host,
            corner,
            aspect,
            area: Cell::new(area),
            size: Cell::new(size),
            shown: Cell::new(size),
            docked: false,
            origin: Cell::new((0.0, 0.0)),
            spot: Cell::new(Spot::default()),
            wish: Cell::new(0.0),
            flight: RefCell::new(None),
            glide: RefCell::new(None),
            swap: Cell::new(None),
            output: Cell::new(None),
        };
        pip.place_picture();
        pip
    }

    /// Où elle est perchée (les règles de l'envol : `flight.rs`).
    pub fn perch(&self) -> Perch {
        let area = self.area.get();
        Perch {
            size: self.shown.get(),
            right: self.corner.right(),
            bottom: self.corner.bottom(),
            margin: rules::MARGIN,
            screen: (area.width, area.height),
        }
    }

    /// L'image dans la fenêtre (son cadre ôté), et sa taille en pixels à l'échelle de l'écran.
    pub fn picture(&self) -> (Box2, (u32, u32)) {
        let (p, scale) = (self.host.picture.get(), self.host.scale.get());
        let px = |v: f64| ((v * scale).round() as u32).max(1);
        let picture = Box2 {
            x: p.x,
            y: p.y,
            width: p.width,
            height: p.height,
        };
        (picture, (px(p.width), px(p.height)))
    }

    /// L'image occupe la fenêtre (telle qu'elle est posée) moins son cadre.
    fn place_picture(&self) {
        let ((w, h), (x, y)) = (self.shown.get(), self.origin.get());
        let inset = PipFrame::of_platform().inset();
        self.host.picture.set(RectPt {
            x: x + inset,
            y: y + inset,
            width: (w - 2.0 * inset).max(1.0),
            height: (h - 2.0 * inset).max(1.0),
        });
    }

    /// Le cadre d'une fenêtre de cette taille, repère de l'écran (place supposée : son coin, à la marge).
    fn boxed(&self, (w, h): (f64, f64)) -> Box2 {
        if self.docked {
            return self.docked_box((w, h));
        }
        let a = self.area.get();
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

    /// Une taille demandée (une fenêtre en superposition ne se déplace pas).
    pub fn request(&self, b: &Box2) {
        self.size.set((b.width, b.height));
        self.wish.set(b.width - 2.0 * PipFrame::of_platform().inset());
    }

    /// La fenêtre a pris la taille `size`, à l'échelle `scale` de son écran : l'image s'y range.
    /// `false` : rien n'a changé.
    pub fn configured(&self, size: (f64, f64), scale: f64) -> bool {
        let rescaled = scale > 0.0 && self.host.scale.replace(scale) != scale;
        if self.shown.replace(size) == size && !rescaled {
            return false;
        }
        self.place_picture();
        true
    }

    /// La taille de la VIDÉO demandée (la fenêtre, cadre ôté).
    pub fn video_size(&self) -> (f64, f64) {
        let (w, h) = self.size.get();
        let inset = PipFrame::of_platform().inset();
        ((w - 2.0 * inset).max(1.0), (h - 2.0 * inset).max(1.0))
    }

    pub fn mode(&self) -> PipMode {
        match self.docked {
            true => PipMode::Docked,
            false => PipMode::Floating,
        }
    }

    /// Le coin qui la tient : celui de l'écran (flottante), le plus proche de la zone (ancrée).
    pub fn corner(&self) -> Corner {
        match self.docked {
            true => {
                let (right, bottom) = super::docked::held(self.spot.get());
                Corner::of(right, bottom)
            }
            false => self.corner,
        }
    }

    pub fn area(&self) -> Box2 {
        self.area.get()
    }

    /// L'écran où le compositeur a posé la fenêtre (les bornes en dépendent).
    pub fn set_area(&self, area: Box2) {
        self.area.set(area);
    }

    pub fn size(&self) -> (f64, f64) {
        self.size.get()
    }

    /// Les bornes de la largeur de la vidéo : sur cet écran, ou dans la fenêtre (ancrée).
    pub fn limits(&self) -> WidthLimits {
        rules::width_limits(self.aspect, &self.area.get(), rules::max_share(self.docked))
    }

    /// Bancs : le cadre de la fenêtre à l'écran, telle qu'elle est POSÉE (x, y, largeur, hauteur ;
    /// points, haut à gauche).
    pub fn frame(&self) -> (f64, f64, f64, f64) {
        let b = match self.docked {
            true => self.card(),
            false => self.boxed(self.shown.get()),
        };
        (b.x, b.y, b.width, b.height)
    }

    /// La fenêtre qui reçoit la vidéo prêtée (son `PipHost`).
    pub fn host(&self) -> *const c_void {
        (&*self.host as *const PipHost).cast()
    }

    /// Une autre taille (molette) : la place VISÉE, dans son coin.
    pub fn retarget(&mut self, _mode: PipMode, video: (f64, f64)) -> Box2 {
        let (w, h) = rules::window_size(
            video.0,
            video.1,
            self.aspect,
            &self.area.get(),
            rules::max_share(self.docked),
        );
        let inset = 2.0 * PipFrame::of_platform().inset();
        self.boxed((w + inset, h + inset))
    }

    /// Un bord tiré : la main demande une FENÊTRE de taille `proposed` ; la place visée, au ratio
    /// de l'image et dans les bornes (`resize::pulled_size`), dans son coin.
    pub fn pulled(&self, lead: Lead, proposed: (f64, f64)) -> Box2 {
        let inset = 2.0 * PipFrame::of_platform().inset();
        let video = (proposed.0 - inset, proposed.1 - inset);
        let (w, h) = resize::pulled_size(lead, video, self.aspect, self.limits());
        self.boxed((w + inset, h + inset))
    }
}

#[cfg(test)]
#[path = "linux_window_tests.rs"]
mod tests;

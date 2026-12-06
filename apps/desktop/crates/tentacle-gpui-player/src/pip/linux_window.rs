//! Le PiP de Linux : une CARTE dans la fenêtre de l'application (un seul mode depuis le 05/12/2026,
//! `linux_docked.rs`). La vidéo reste la sous-surface de cette fenêtre, PRÊTÉE à la carte
//! (`video/surface/linux_wayland/lend.rs`) ; `view.rs` dessine le cadre et les boutons dans un popup
//! qui couvre la fenêtre. La taille (molette, bord tiré) se change sur place : le coin tenu ne bouge
//! pas, les deux bords d'en face se tirent (`resize.rs`). Deux tailles : celle DEMANDÉE (les gestes
//! partent d'elle) et celle MONTRÉE — l'image suit la seconde, jamais en avance sur son cadre.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;

use super::docked::Place;
use super::flight::Perch;
use super::geometry::PipFrame;
use super::linux_flight::{Flight, Swap};
use super::resize::{self, Lead};
use super::rules::{self, Box2, WidthLimits};
use crate::contract::PipMode;
use crate::video::surface::{PipHost, RectPt};

/// Le coin qui tient la carte.
#[path = "linux_corner.rs"]
mod corner;
pub use corner::Corner;

/// Le PiP ancré dans la fenêtre de l'application.
#[path = "linux_docked.rs"]
mod docked_card;

pub struct PipWindow {
    /// Stable (en boîte) : la surface vidéo prêtée en garde l'adresse.
    host: Box<PipHost>,
    aspect: f64,
    /// La zone de la page (repère de la fenêtre de l'application).
    area: Cell<Box2>,
    /// La taille DEMANDÉE, en points : les gestes partent d'elle.
    size: Cell<(f64, f64)>,
    /// La taille MONTRÉE : l'image la suit.
    shown: Cell<(f64, f64)>,
    /// Le coin haut-gauche de la carte dans la fenêtre, et sa place retenue.
    origin: Cell<(f64, f64)>,
    place: Cell<Place>,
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
    /// Où elle est perchée (les règles de l'envol : `flight.rs`).
    pub fn perch(&self) -> Perch {
        let area = self.area.get();
        let corner = self.corner();
        Perch {
            size: self.shown.get(),
            right: corner.right(),
            bottom: corner.bottom(),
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

    /// La carte d'une taille `(w, h)` : son coin tenu ne bouge pas, et elle reste dans la zone.
    fn boxed(&self, (w, h): (f64, f64)) -> Box2 {
        self.docked_box((w, h))
    }

    /// Une taille demandée.
    pub fn request(&self, b: &Box2) {
        self.size.set((b.width, b.height));
        self.wish.set(b.width - 2.0 * PipFrame::of_platform().inset());
    }

    /// La taille de la VIDÉO demandée (la fenêtre, cadre ôté).
    pub fn video_size(&self) -> (f64, f64) {
        let (w, h) = self.size.get();
        let inset = PipFrame::of_platform().inset();
        ((w - 2.0 * inset).max(1.0), (h - 2.0 * inset).max(1.0))
    }

    /// Toujours ancrée (`rules::detaches`).
    pub fn mode(&self) -> PipMode {
        PipMode::Docked
    }

    /// Le coin qui la tient : celui du bord qu'elle tient sur chaque axe.
    pub fn corner(&self) -> Corner {
        let (right, bottom) = self.place.get().held();
        Corner::of(right, bottom)
    }

    pub fn size(&self) -> (f64, f64) {
        self.size.get()
    }

    /// Les bornes de la largeur de la vidéo, dans la page.
    pub fn limits(&self) -> WidthLimits {
        rules::width_limits(self.aspect, &self.area.get(), rules::max_share(true))
    }

    /// Bancs : le cadre de la fenêtre à l'écran, telle qu'elle est POSÉE (x, y, largeur, hauteur ;
    /// points, haut à gauche).
    pub fn frame(&self) -> (f64, f64, f64, f64) {
        let b = self.card();
        (b.x, b.y, b.width, b.height)
    }

    /// La fenêtre qui reçoit la vidéo prêtée (son `PipHost`).
    pub fn host(&self) -> *const c_void {
        (&*self.host as *const PipHost).cast()
    }

    /// Une autre taille (molette) : la place VISÉE, dans son coin.
    pub fn retarget(&mut self, _mode: PipMode, video: (f64, f64)) -> Box2 {
        let (w, h) = rules::window_size(video.0, video.1, self.aspect, &self.area.get(), rules::max_share(true));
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

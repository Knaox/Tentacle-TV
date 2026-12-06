//! Le PiP ANCRÉ de Linux (04/12/2026, demande de Damien : « le PiP déborde de l'application et ne
//! la suit pas ») : la « fenêtre » PiP est une CARTE dans la fenêtre de l'application. La vidéo
//! reste la sous-surface de cette fenêtre, rangée au-dessus de la page (`PipHost::above`) ; le
//! cadre et les boutons sont dessinés par un popup de GPUI (`xdg_popup`) qui couvre la fenêtre
//! (`video/pip_docked.rs`). Deux surfaces FILLES de la fenêtre : elles la suivent par construction
//! — aucune place d'écran n'est devinée. `area` est ici la zone de la page, `origin` le coin
//! haut-gauche de la carte dans la fenêtre ; ses règles sont pures (`docked.rs`).

use std::cell::{Cell, RefCell};

use super::super::docked::{self, Place, Spot};
use super::super::flight::{self, Home};
use super::super::geometry::{PipFrame, picture_in};
use super::super::rules::{self, Box2};
use super::PipWindow;
use crate::video::surface::{PipHost, RectPt, WindowAnchor};

/// La taille de la CARTE (la vidéo et son cadre) pour une vidéo demandée, bornée par la zone
/// (45 % de la fenêtre, la part du mode ancré de la référence) — et jamais plus grande qu'elle,
/// marges comprises (`docked::fit`).
pub fn card_size(video: (f64, f64), aspect: f64, zone: &Box2) -> (f64, f64) {
    let (w, h) = rules::window_size(video.0, video.1, aspect, zone, rules::max_share(true));
    let inset = PipFrame::of_platform().inset();
    let edge = 2.0 * (inset + docked::margin());
    let (w, h) = docked::fit((zone.width - edge, zone.height - edge), (w, h));
    (w + 2.0 * inset, h + 2.0 * inset)
}

/// La place de la carte au PiP qui s'ouvre : celle retenue (`place`) ; sinon celle qu'en disait
/// l'ancienne part de course (`spot`, retenue avant le 05/12), ou le coin bas-droit.
fn opening_place(zone: &Box2, card: (f64, f64), place: Option<Place>, spot: Spot) -> Place {
    place.unwrap_or_else(|| {
        let margin = docked::margin();
        docked::place_of(zone, card, margin, docked::origin(zone, card, margin, spot))
    })
}

impl PipWindow {
    /// Le PiP ancré dans la fenêtre de `main` : la carte d'une vidéo `video` dans `zone`, à la
    /// place retenue (`opening_place`). `scale` : l'échelle de la fenêtre de l'application.
    pub fn adopt_docked(
        main: &WindowAnchor,
        zone: Box2,
        video: (f64, f64),
        aspect: f64,
        scale: f64,
        remembered: (Option<Place>, Spot),
    ) -> Self {
        let card = card_size(video, aspect, &zone);
        let place = opening_place(&zone, card, remembered.0, remembered.1);
        let host = Box::new(PipHost {
            surface: main.surface(),
            scale: Cell::new(if scale > 0.0 { scale } else { main.scale() }),
            picture: Cell::new(RectPt::default()),
            above: true,
        });
        let pip = Self {
            host,
            aspect,
            area: Cell::new(zone),
            size: Cell::new(card),
            shown: Cell::new(card),
            origin: Cell::new(docked::origin_at(&zone, card, docked::margin(), place)),
            place: Cell::new(place),
            wish: Cell::new(video.0),
            flight: RefCell::new(None),
            glide: RefCell::new(None),
            swap: Cell::new(None),
            output: Cell::new(None),
        };
        pip.place_picture();
        pip
    }

    /// La zone de la page (repère de la fenêtre de l'application).
    pub fn zone(&self) -> Box2 {
        self.area.get()
    }

    /// La carte telle qu'elle est MONTRÉE (repère de la fenêtre de l'application).
    pub fn card(&self) -> Box2 {
        let ((x, y), (width, height)) = (self.origin.get(), self.shown.get());
        Box2 { x, y, width, height }
    }

    /// Là où la carte VA (la cible d'un glissement de molette en cours), sinon là où elle est.
    fn aimed(&self) -> Box2 {
        let gliding = self.glide.borrow().as_ref().map(|glide| glide.destination());
        gliding.unwrap_or_else(|| self.card())
    }

    /// Une carte de taille `card` : le coin tenu ne bouge pas, et elle reste dans la zone.
    pub(super) fn docked_box(&self, card: (f64, f64)) -> Box2 {
        let held = self.place.get().held();
        docked::resized(&self.area.get(), &self.aimed(), card, docked::margin(), held)
    }

    /// La carte est montrée en `b` (sans attendre personne : elle est dans NOTRE fenêtre).
    pub fn settle_card(&self, b: &Box2) {
        self.origin.set((b.x, b.y));
        self.shown.set((b.width, b.height));
        self.place_picture();
    }

    /// La main porte la carte : son coin haut-gauche demandé en `to`, gardé dans la zone.
    pub fn carried(&self, to: (f64, f64)) -> Box2 {
        let (width, height) = self.shown.get();
        let (x, y) = docked::clamp(&self.area.get(), (width, height), docked::margin(), to);
        Box2 { x, y, width, height }
    }

    /// Un geste est fini (carte lâchée, bord lâché, cran de molette) : la place que dit `b`,
    /// exactement là où la main l'a laissée.
    pub fn place_at(&self, b: &Box2) -> Place {
        let place = docked::place_of(&self.area.get(), (b.width, b.height), docked::margin(), (b.x, b.y));
        self.place.set(place);
        place
    }

    /// La fenêtre de l'application a changé (taille, échelle, plein écran) : sa zone est `zone` ;
    /// la carte y est re-bornée — à la largeur VOULUE si elle y tient de nouveau — et reposée à sa
    /// place retenue : au même écart du bord qu'elle tient, repoussée seulement si elle n'y tient plus.
    pub fn refit(&self, zone: Box2, scale: f64) -> Box2 {
        let card = card_size((self.wish.get(), 0.0), self.aspect, &zone);
        self.area.set(zone);
        if scale > 0.0 {
            self.host.scale.set(scale);
        }
        let (x, y) = docked::origin_at(&zone, card, docked::margin(), self.place.get());
        let b = Box2 {
            x,
            y,
            width: card.0,
            height: card.1,
        };
        self.size.set(card);
        self.glide.borrow_mut().take();
        self.settle_card(&b);
        b
    }

    /// D'où l'image part et où elle revient : l'image du lecteur dans la fenêtre — une place
    /// CONNUE dans tous ses états ; fenêtre jamais dite : `flight::far_end`.
    pub fn far_end(&self, home: &Home, aspect: f64) -> Box2 {
        if home.slot.width >= 1.0 && home.slot.height >= 1.0 {
            return picture_in(&home.slot, aspect);
        }
        let (slot, _) = self.picture();
        flight::far_end(home, aspect, &self.perch(), &slot)
    }
}

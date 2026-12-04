//! Le PiP ANCRÉ de macOS, sa PLACE (04/12/2026, K-8 — « le PiP ne reste pas attaché à l'app ») :
//! la carte vit dans la ZONE DE LA PAGE de la fenêtre de l'application (son contenu, sous le
//! bandeau des feux), aux règles pures de Linux (`docked.rs`) — une place retenue comme une PART
//! de la course libre, que la main choisit en portant la carte, et qu'elle garde quand la fenêtre
//! change de taille. La fenêtre PiP en est une fenêtre FILLE (`macos_docking.rs`) : le serveur
//! de fenêtres la déplace avec elle, sans retard. Ses bords d'en face du coin tenu se TIRENT
//! (`resize.rs`), dans les deux modes : la poignée est à nous (`view_hand.rs`), plus de bord
//! d'AppKit — ancrée, il aurait laissé la carte grandir hors de l'application.

use std::cell::Cell;

use objc2::MainThreadMarker;
use objc2_app_kit::NSWindow;

use super::docked::{self, Spot};
use super::macos_geometry::{primary_height, to_rules};
use super::macos_window::PipWindow;
use super::resize::{self, Grips, Lead};
use super::rules::{self, Box2};
use crate::contract::PipMode;

/// Ce que l'ancrage partage avec la fenêtre PiP : il repose la carte quand la fenêtre de
/// l'application bouge ou change de taille.
pub(super) struct DockState {
    /// La place retenue de la carte.
    pub(super) spot: Cell<Spot>,
    /// La largeur de VIDÉO voulue : une fenêtre trop petite la borne, regrandie elle la rend.
    pub(super) wish: Cell<f64>,
    pub(super) aspect: f64,
    /// La marge de l'ombre et le liseré, autour de la vidéo.
    pub(super) inset: f64,
}

impl DockState {
    /// La carte (la vidéo et son cadre) à la largeur voulue, bornée par `zone` (45 %).
    pub(super) fn card(&self, zone: &Box2) -> (f64, f64) {
        let (w, h) = rules::window_size(self.wish.get(), 0.0, self.aspect, zone, rules::max_share(true));
        (w + 2.0 * self.inset, h + 2.0 * self.inset)
    }

    /// Une carte de taille `card` à sa place retenue dans `zone`.
    pub(super) fn placed(&self, zone: &Box2, card: (f64, f64)) -> Box2 {
        let (x, y) = docked::origin(zone, card, docked::margin(), self.spot.get());
        Box2 {
            x,
            y,
            width: card.0,
            height: card.1,
        }
    }
}

/// La zone de la page de la fenêtre `main` (repère des règles) : son contenu, sous le bandeau.
pub(super) fn page_zone(main: &NSWindow, ph: f64) -> Box2 {
    let content = to_rules(main.contentRectForFrameRect(main.frame()), ph);
    let band = f64::from(f32::from(tentacle_gpui_kit::theme::BAND_HEIGHT)).min(content.height);
    Box2 {
        y: content.y + band,
        height: content.height - band,
        ..content
    }
}

impl PipWindow {
    /// Le coin qui TIENT la fenêtre (à droite, en bas) : ancrée, celui de sa place ; flottante, le
    /// plus proche du bord de l'écran. Ses bords d'en face se tirent, elle grandit vers le milieu.
    fn held(&self, mtm: MainThreadMarker) -> (bool, bool) {
        match self.mode() {
            PipMode::Docked => docked::held(self.dock.spot.get()),
            PipMode::Floating => {
                let ((area, _), b) = (self.zone(PipMode::Floating, mtm), self.current());
                (
                    b.x + b.width / 2.0 > area.x + area.width / 2.0,
                    b.y + b.height / 2.0 > area.y + area.height / 2.0,
                )
            }
        }
    }

    /// Les bords que la main peut tirer (ceux d'en face du coin tenu).
    pub fn grips(&self) -> Grips {
        let held = MainThreadMarker::new().map_or((true, true), |mtm| self.held(mtm));
        Grips::facing(held.0, held.1)
    }

    /// La main PORTE la carte ancrée : son coin haut-gauche demandé en `to` (repère des règles),
    /// gardé dans la zone de la page — elle n'en sort jamais. `None` : flottante.
    pub fn carried(&self, to: (f64, f64)) -> Option<Box2> {
        let mtm = MainThreadMarker::new().filter(|_| self.mode() == PipMode::Docked)?;
        let ((zone, _), b) = (self.zone(PipMode::Docked, mtm), self.current());
        let (x, y) = docked::clamp(&zone, (b.width, b.height), docked::margin(), to);
        Some(Box2 { x, y, ..b })
    }

    /// La main TIRE un bord : la taille de FENÊTRE qu'elle demande, `lead` menant. Le ratio et les
    /// bornes du mode sont tenus, le coin tenu au DÉBUT du geste ne bouge pas ; ancrée, la carte
    /// reste dans la zone de la page.
    pub fn pulled(&self, lead: Lead, proposed: (f64, f64)) -> Option<Box2> {
        let mtm = MainThreadMarker::new()?;
        let docked = self.mode() == PipMode::Docked;
        let (area, share) = self.zone(self.mode(), mtm);
        let held = self.pulling.get().unwrap_or_else(|| self.held(mtm));
        self.pulling.set(Some(held));
        let frame = 2.0 * self.inset;
        let limits = rules::width_limits(self.aspect, &area, share);
        let (w, h) = resize::pulled_size(lead, (proposed.0 - frame, proposed.1 - frame), self.aspect, limits);
        let margin = if docked { docked::margin() } else { 0.0 };
        if docked {
            self.dock.wish.set(w);
        }
        Some(docked::resized(
            &area,
            &self.current(),
            (w + frame, h + frame),
            margin,
            held,
        ))
    }

    /// Un geste est fini (carte lâchée, bord lâché, cran de molette) : ancrée, la place que dit le
    /// cadre `b` est retenue par la fenêtre, et rendue (l'appelant l'écrit sur l'appareil).
    pub fn settle_spot(&self, b: &Box2) -> Option<Spot> {
        self.pulling.set(None);
        let mtm = MainThreadMarker::new().filter(|_| self.mode() == PipMode::Docked)?;
        let (zone, _) = self.zone(PipMode::Docked, mtm);
        let card = (b.width, b.height);
        let spot = docked::spot_of(&zone, card, docked::margin(), (b.x, b.y), self.dock.spot.get());
        self.dock.spot.set(spot);
        Some(spot)
    }

    /// L-2 : la fenêtre PiP vue du contenu de la fenêtre de l'application (points, origine en
    /// haut à gauche de ce contenu), bornée à lui — là où la page ne doit rien sentir du pointeur
    /// (`cover.rs`). `None` : cachée (ancrée, la principale ailleurs), ou hors de la fenêtre.
    pub fn cover_in_page(&self) -> Option<Box2> {
        let mtm = MainThreadMarker::new().filter(|_| self.panel.isVisible())?;
        let content = to_rules(
            self.main.contentRectForFrameRect(self.main.frame()),
            primary_height(mtm),
        );
        super::cover::cover_in_page(&self.current(), &content)
    }

    /// La zone de la page de l'application à l'écran (repère des règles) — bancs.
    #[cfg_attr(not(feature = "bench"), allow(dead_code))]
    pub fn page(&self) -> Option<Box2> {
        MainThreadMarker::new().map(|mtm| page_zone(&self.main, primary_height(mtm)))
    }
}

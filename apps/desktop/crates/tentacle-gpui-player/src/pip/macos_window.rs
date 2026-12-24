//! La fenêtre PiP de macOS : la fenêtre GPUI du PiP (un `NSPanel` non activant, `view.rs` y dessine
//! le cadre et les boutons de la référence), à qui la couche vidéo est PRÊTÉE
//! (`compositor_pip_window_mac.mm` de la coquille). Ancré (le défaut) : une fenêtre FILLE de la
//! fenêtre principale, à sa place retenue dans la zone de la page, qu'elle ne quitte pas
//! (`macos_docking.rs`, `macos_docked.rs`). Flottant : au-dessus des autres fenêtres, sur tous
//! les bureaux, plein écran compris. Coins arrondis par la couche ; aucune ombre de fenêtre
//! transparente (CLAUDE.md, « Coût GPU » : recalculée à chaque image).
//!
//! Ses BORDS se tirent par NOTRE poignée (`view_hand.rs`), aux règles communes (`resize.rs`) :
//! le masque `Resizable` d'AppKit n'est plus posé — ancrée, il laissait la carte grandir hors de
//! l'application, et tenait le ratio de la FENÊTRE, cadre compris, pas celui de l'image.
//!
//! Le cadre et l'apparition passent par la file `macos_ops.rs` : jamais pendant une mise à jour de
//! GPUI (défaut E-1).
//!
//! En ARRIÈRE-PLAN (`--background`, bancs) la fenêtre naît DERRIÈRE, juste au-dessus de la
//! fenêtre principale, et ne flotte jamais : elle ne passe pas devant l'écran de l'utilisateur.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::OnceLock;

use crate::contract::PipMode;
use objc2::rc::Retained;
use objc2::{ClassType, MainThreadMarker};
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSPanel, NSView, NSWindow, NSWindowCollectionBehavior,
    NSWindowOrderingMode,
};
use objc2_foundation::{NSObjectProtocol, NSSize, NSString};

use super::docked::{self, Spot};
use super::macos_docked::{DockState, page_zone};
use super::macos_docking::Docking;
use super::macos_geometry::{caption, primary_height, to_appkit, to_rules};
use super::macos_host::PipHost;
use super::macos_observe::SizeWatch;
use super::macos_ops::PanelOps;
use super::rules::{self, Box2};
use crate::video::surface::WindowAnchor;

/// L'app tourne en arrière-plan (bancs) : la fenêtre PiP ne passe jamais devant.
fn behind() -> bool {
    static BEHIND: OnceLock<bool> = OnceLock::new();
    *BEHIND.get_or_init(crate::hooks::background)
}

pub struct PipWindow {
    /// La fenêtre de GPUI (un `GPUIPanel`, sous-classe de `NSPanel`, non activant).
    pub(super) panel: Retained<NSPanel>,
    /// Le cadre et l'apparition, hors des mises à jour de GPUI.
    ops: PanelOps,
    host: PipHost,
    pub(super) main: Retained<NSWindow>,
    mode: PipMode,
    pub(super) aspect: f64,
    /// La marge de l'ombre et le liseré, autour de la vidéo.
    pub(super) inset: f64,
    /// Les avis de taille et de place d'AppKit (retirés avec la fenêtre).
    _watch: SizeWatch,
    /// L'ancrage à la fenêtre principale (mode ancré seulement).
    docking: Option<Docking>,
    /// Ancrée : sa place et sa largeur voulue, partagées avec l'ancrage (`macos_docked.rs`).
    pub(super) dock: Rc<DockState>,
    /// Le coin tenu pendant le tirage d'un bord en cours (pris à son premier mouvement).
    pub(super) pulling: Cell<Option<(bool, bool)>>,
}

/// D'où et comment naît la fenêtre PiP.
pub struct PipStart {
    pub mode: PipMode,
    /// La taille de la VIDÉO demandée.
    pub size: (f64, f64),
    /// Le ratio de l'image.
    pub aspect: f64,
    /// La marge de l'ombre et le liseré, autour de la vidéo.
    pub inset: f64,
    /// L'image du lecteur (repère des règles), d'où la fenêtre part ; `None` : posée à sa place.
    pub from: Option<Box2>,
    /// Ancrée : la place retenue de la carte dans la fenêtre de l'application.
    pub spot: Spot,
}

impl PipWindow {
    /// Fait de la fenêtre GPUI de `anchor` la fenêtre PiP, près de la fenêtre de `main_view` :
    /// la vidéo sous sa vue, en retrait du cadre. `on_resize` : la fenêtre a changé de taille (la
    /// sortie de mpv suit) ; `on_move` : elle a changé de place (ses bords tirables peuvent
    /// changer). Rend aussi la place VISÉE, où l'appelant l'anime.
    pub fn adopt(
        anchor: &WindowAnchor,
        main_view: &NSView,
        start: PipStart,
        on_resize: Box<dyn Fn(NSSize)>,
        on_move: Box<dyn Fn()>,
    ) -> Option<(Self, Box2)> {
        let PipStart {
            mode,
            size,
            aspect,
            inset,
            from,
            spot,
        } = start;
        let main = main_view.window()?;
        let window = anchor.view().window()?;
        // SAFETY : une fenêtre GPUI de genre `PopUp` est un `GPUIPanel`, sous-classe de `NSPanel`.
        if !window.isKindOfClass(NSPanel::class()) {
            return None;
        }
        let panel: Retained<NSPanel> = unsafe { Retained::cast_unchecked(window) };
        panel.setHidesOnDeactivate(false);
        panel.setBecomesKeyOnlyIfNeeded(true);
        // Le glisser est mené par la vue (flottante seulement) : jamais par le fond de la fenêtre.
        panel.setMovableByWindowBackground(false);
        panel.setTitle(&NSString::from_str(caption(mode)));
        let host = PipHost::under(anchor, inset)?;
        let ops = PanelOps::new(&panel);
        let watch = SizeWatch::start(&panel, host.view_retained(), on_resize, on_move);
        let dock = Rc::new(DockState {
            spot: Cell::new(spot),
            wish: Cell::new(size.0),
            aspect,
            inset,
        });
        let mut pip = Self {
            panel,
            ops,
            host,
            main,
            mode,
            aspect,
            inset,
            _watch: watch,
            docking: None,
            dock,
            pulling: Cell::new(None),
        };
        // La fenêtre naît sur l'image du lecteur (`from`), d'où l'appelant l'anime vers son coin :
        // posée au tour suivant, puis montrée (la file garde l'ordre).
        let target = pip.retarget(mode, size);
        pip.place(from.as_ref().unwrap_or(&target));
        // Ancré, l'ancrage la montre lui-même (au-dessus de la principale, sur son Space).
        pip.start_mode(mode);
        if mode == PipMode::Floating {
            pip.show_floating();
        }
        Some((pip, target))
    }

    /// La fenêtre est-elle à l'écran ? (Elle se montre au tour de boucle qui suit sa naissance.)
    pub fn is_up(&self) -> bool {
        self.panel.isVisible()
    }

    /// Le cadre de la fenêtre en ce moment (repère des règles) ; une place demandée et pas encore
    /// jouée fait foi (l'animation part d'elle).
    pub fn current(&self) -> Box2 {
        let ph = MainThreadMarker::new().map(primary_height).unwrap_or(0.0);
        to_rules(self.ops.frame(), ph)
    }

    /// Pose la fenêtre (une image d'une animation, ou sa place finale), au tour suivant de la
    /// boucle : jamais pendant la mise à jour de GPUI qui la demande.
    pub fn place(&self, b: &Box2) {
        let ph = MainThreadMarker::new().map(primary_height).unwrap_or(0.0);
        self.ops.place(to_appkit(b, ph));
    }

    /// La taille de la VIDÉO en ce moment (la fenêtre, cadre ôté).
    pub fn video_size(&self) -> (f64, f64) {
        let f = self.ops.frame();
        (
            (f.size.width - 2.0 * self.inset).max(1.0),
            (f.size.height - 2.0 * self.inset).max(1.0),
        )
    }

    pub fn mode(&self) -> PipMode {
        self.mode
    }

    /// Bancs : le cadre de la fenêtre à l'écran (x, y, largeur, hauteur ; repère d'AppKit).
    pub fn frame(&self) -> (f64, f64, f64, f64) {
        let f = self.ops.frame();
        (f.origin.x, f.origin.y, f.size.width, f.size.height)
    }

    /// La vue qui reçoit la couche vidéo prêtée.
    pub fn host_view(&self) -> &NSView {
        self.host.view()
    }

    /// La vidéo va repartir au lecteur (`PipHost::yields`).
    pub fn yields(&self) {
        self.host.yields();
    }

    /// La zone du mode (repère des règles) et la part que le PiP peut en prendre : la zone de la
    /// page de la fenêtre principale (ancré), l'écran visible (flottant).
    pub(super) fn zone(&self, mode: PipMode, mtm: MainThreadMarker) -> (Box2, f64) {
        let ph = primary_height(mtm);
        let area = match mode {
            PipMode::Docked => page_zone(&self.main, ph),
            PipMode::Floating => {
                let screen = self.main.screen().map(|s| s.visibleFrame());
                to_rules(screen.unwrap_or(self.main.frame()), ph)
            }
        };
        (area, rules::max_share(mode == PipMode::Docked))
    }

    /// Ancré ou flottant, et sa taille (bornée par la part permise de la zone) : la place VISÉE,
    /// que l'appelant pose d'un coup ou anime (`video/pip_motion.rs`). Même mode : le coin tenu ne
    /// bouge pas. Épinglée : sa place retenue dans l'application ; détachée : sur place.
    pub fn retarget(&mut self, mode: PipMode, size: (f64, f64)) -> Box2 {
        let Some(mtm) = MainThreadMarker::new() else {
            return self.current();
        };
        let (area, share) = self.zone(mode, mtm);
        let (w, h) = rules::window_size(size.0, size.1, self.aspect, &area, share);
        // La fenêtre est la vidéo et son cadre.
        let card = (w + 2.0 * self.inset, h + 2.0 * self.inset);
        let shown = self.panel.isVisible();
        let staying = self.mode == mode && shown;
        let target = match mode {
            PipMode::Docked if staying => {
                // Une taille choisie (un cran de molette) : c'est elle qui est voulue désormais.
                self.dock.wish.set(w);
                let held = docked::held(self.dock.spot.get());
                docked::resized(&area, &self.current(), card, docked::margin(), held)
            }
            PipMode::Docked => {
                // La largeur demandée reste voulue : une fenêtre regrandie la rendra.
                self.dock.wish.set(size.0.max(w));
                self.dock.placed(&area, card)
            }
            PipMode::Floating if shown => rules::resize_in_place(&self.current(), card.0, card.1, &area),
            PipMode::Floating => rules::corner_placement(card.0, card.1, &area),
        };
        if self.mode != mode {
            self.mode = mode;
            self.start_mode(mode);
        }
        target
    }

    /// Le niveau, les bureaux et l'ancrage du mode.
    fn start_mode(&mut self, mode: PipMode) {
        self.panel.setTitle(&NSString::from_str(caption(mode)));
        match mode {
            PipMode::Docked => {
                // Fille de la fenêtre de l'application, sur SON Space — plein écran compris (L-1) :
                // `FullScreenAuxiliary` (que la fenêtre PopUp de GPUI porte à sa naissance, et que
                // `Default` lui retirait) l'admet dans le Space plein écran de sa mère.
                self.panel
                    .setCollectionBehavior(NSWindowCollectionBehavior::FullScreenAuxiliary);
                if self.docking.is_none() {
                    let dock = self.dock.clone();
                    self.docking = Some(Docking::start(&self.ops, &self.panel, &self.main, dock));
                }
            }
            PipMode::Floating if behind() => {
                // Banc : libre, mais au niveau des fenêtres ordinaires (jamais au-dessus des autres apps).
                self.docking = None;
                self.panel.setLevel(NSNormalWindowLevel);
            }
            PipMode::Floating => {
                self.docking = None;
                self.panel.setLevel(NSFloatingWindowLevel);
                self.panel.setCollectionBehavior(
                    NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
                );
            }
        }
    }

    /// Flottant : devant (banc : juste au-dessus de la principale, derrière les autres apps), au
    /// tour suivant — après sa place.
    fn show_floating(&self) {
        let (panel, main) = (self.panel.clone(), self.main.clone());
        self.ops.run(move || {
            if behind() {
                panel.orderWindow_relativeTo(NSWindowOrderingMode::Above, main.windowNumber());
            } else {
                panel.orderFrontRegardless();
            }
        });
    }
}

impl Drop for PipWindow {
    fn drop(&mut self) {
        self.docking = None;
        // Ce qui reste en file (une image d'animation, l'apparition) ne se joue plus.
        self.ops.close();
        // La fenêtre est à GPUI : elle part par `remove_window` ; ici elle s'efface seulement.
        self.panel.orderOut(None);
    }
}

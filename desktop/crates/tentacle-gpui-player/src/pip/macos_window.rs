//! La fenêtre PiP de macOS : la fenêtre GPUI du PiP (un `NSPanel` non activant, `view.rs` y dessine
//! le cadre et les boutons de la référence), à qui la couche vidéo est PRÊTÉE
//! (`compositor_pip_window_mac.mm` de la coquille). Ancré : devant
//! l'application, dans le coin de la fenêtre principale, SANS en être une fenêtre fille
//! (`macos_docking.rs`, défaut P-iP-1). Flottant : au-dessus des autres
//! fenêtres, sur tous les bureaux, plein écran compris. Coins arrondis par la couche ; aucune
//! ombre de fenêtre transparente (CLAUDE.md, « Coût GPU » : recalculée à chaque image).
//!
//! Le cadre et l'apparition passent par la file `macos_ops.rs` : jamais pendant une mise à jour de
//! GPUI (défaut E-1).
//!
//! En ARRIÈRE-PLAN (`--background`, bancs) la fenêtre naît DERRIÈRE, juste au-dessus de la
//! fenêtre principale, et ne flotte jamais : elle ne passe pas devant l'écran de l'utilisateur.

use std::ptr::NonNull;
use std::sync::OnceLock;

use crate::contract::PipMode;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{ClassType, MainThreadMarker};
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSPanel, NSView, NSWindow, NSWindowCollectionBehavior,
    NSWindowOrderingMode,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol, NSSize, NSString};

use super::macos_docking::Docking;
use super::macos_geometry::{caption, primary_height, to_appkit, to_rules};
use super::macos_host::PipHost;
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
    panel: Retained<NSPanel>,
    /// Le cadre et l'apparition, hors des mises à jour de GPUI.
    ops: PanelOps,
    host: PipHost,
    main: Retained<NSWindow>,
    mode: PipMode,
    aspect: f64,
    /// La marge de l'ombre et le liseré, autour de la vidéo.
    inset: f64,
    observer: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    /// L'ancrage à la fenêtre principale (mode ancré seulement).
    docking: Option<Docking>,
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
}

impl PipWindow {
    /// Fait de la fenêtre GPUI de `anchor` la fenêtre PiP, près de la fenêtre de `main_view` :
    /// la vidéo sous sa vue, en retrait du cadre. `on_resize` : la fenêtre a changé de taille (la
    /// sortie de mpv suit). Rend aussi la place VISÉE (son coin), où l'appelant l'anime.
    pub fn adopt(
        anchor: &WindowAnchor,
        main_view: &NSView,
        start: PipStart,
        on_resize: Box<dyn Fn(NSSize)>,
    ) -> Option<(Self, Box2)> {
        let PipStart {
            mode,
            size,
            aspect,
            inset,
            from,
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
        let mut pip = Self {
            panel,
            ops,
            host,
            main,
            mode,
            aspect,
            inset,
            observer: None,
            docking: None,
        };
        pip.observe_resize(on_resize);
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

    /// Ancré ou flottant, et sa taille (bornée par la part permise de la zone) : la place VISÉE,
    /// que l'appelant pose d'un coup ou anime (`video/pip_motion.rs`).
    pub fn retarget(&mut self, mode: PipMode, size: (f64, f64)) -> Box2 {
        let Some(mtm) = MainThreadMarker::new() else {
            return self.current();
        };
        let ph = primary_height(mtm);
        let (area, share) = match mode {
            PipMode::Docked => (
                self.main.contentRectForFrameRect(self.main.frame()),
                rules::MAX_SHARE_DOCKED,
            ),
            PipMode::Floating => {
                let screen = self
                    .main
                    .screen()
                    .map(|s| s.visibleFrame())
                    .unwrap_or(self.main.frame());
                (screen, rules::MAX_SHARE_FLOATING)
            }
        };
        let area = to_rules(area, ph);
        let (w, h) = rules::window_size(size.0, size.1, self.aspect, &area, share);
        // La fenêtre est la vidéo et son cadre.
        let (w, h) = (w + 2.0 * self.inset, h + 2.0 * self.inset);
        let target = if self.mode == mode && self.panel.isVisible() {
            rules::resize_in_place(&self.current(), w, h, &area)
        } else {
            rules::corner_placement(w, h, &area)
        };
        let frame = 2.0 * self.inset;
        self.panel.setContentAspectRatio(NSSize::new(w, h));
        self.panel.setMinSize(NSSize::new(
            rules::MIN_VIDEO_WIDTH + frame,
            rules::MIN_VIDEO_WIDTH / self.aspect + frame,
        ));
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
                self.panel.setCollectionBehavior(NSWindowCollectionBehavior::Default);
                if self.docking.is_none() {
                    self.docking = Some(Docking::start(&self.ops, &self.panel, &self.main, behind()));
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

    fn observe_resize(&mut self, on_resize: Box<dyn Fn(NSSize)>) {
        let host: Retained<NSView> = self.host.view_retained();
        let block = RcBlock::new(move |_n: NonNull<NSNotification>| on_resize(host.bounds().size));
        let center = NSNotificationCenter::defaultCenter();
        let name = NSString::from_str("NSWindowDidResizeNotification");
        let observer =
            unsafe { center.addObserverForName_object_queue_usingBlock(Some(&name), Some(&self.panel), None, &block) };
        self.observer = Some(observer);
    }
}

impl Drop for PipWindow {
    fn drop(&mut self) {
        if let Some(o) = self.observer.take() {
            let any: &objc2::runtime::AnyObject = (*o).as_ref();
            unsafe { NSNotificationCenter::defaultCenter().removeObserver(any) };
        }
        self.docking = None;
        // Ce qui reste en file (une image d'animation, l'apparition) ne se joue plus.
        self.ops.close();
        // La fenêtre est à GPUI : elle part par `remove_window` ; ici elle s'efface seulement.
        self.panel.orderOut(None);
    }
}

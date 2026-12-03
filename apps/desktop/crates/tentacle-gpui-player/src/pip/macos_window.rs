//! La fenêtre PiP de macOS : la fenêtre GPUI du PiP (un `NSPanel` non activant, `view.rs` y dessine
//! le cadre et les boutons de la référence), à qui la couche vidéo est PRÊTÉE
//! (`compositor_pip_window_mac.mm` de la coquille). Ancré : devant
//! l'application, dans le coin de la fenêtre principale, SANS en être une fenêtre fille
//! (`macos_docking.rs`, défaut P-iP-1). Flottant : au-dessus des autres
//! fenêtres, sur tous les bureaux, plein écran compris. Coins arrondis par la couche ; aucune
//! ombre de fenêtre transparente (CLAUDE.md, « Coût GPU » : recalculée à chaque image).
//!
//! Ses BORDS se tirent : le masque `Resizable` est ajouté ici (GPUI ne le donne qu'à une fenêtre à
//! barre de titre — sans lui AppKit n'offre aucun bord : le PiP ne se redimensionnait qu'à la
//! molette) ; AppKit tient le ratio et les bornes communes (`rules::width_limits`) pendant le
//! geste ; lâché, la fenêtre est reposée au ratio exact de l'image (`settle_after_resize`).
//!
//! Le cadre et l'apparition passent par la file `macos_ops.rs` : jamais pendant une mise à jour de
//! GPUI (défaut E-1).
//!
//! En ARRIÈRE-PLAN (`--background`, bancs) la fenêtre naît DERRIÈRE, juste au-dessus de la
//! fenêtre principale, et ne flotte jamais : elle ne passe pas devant l'écran de l'utilisateur.

use std::sync::OnceLock;

use crate::contract::PipMode;
use objc2::rc::Retained;
use objc2::{ClassType, MainThreadMarker};
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSPanel, NSView, NSWindow, NSWindowCollectionBehavior,
    NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{NSObjectProtocol, NSSize, NSString};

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
    panel: Retained<NSPanel>,
    /// Le cadre et l'apparition, hors des mises à jour de GPUI.
    ops: PanelOps,
    host: PipHost,
    main: Retained<NSWindow>,
    mode: PipMode,
    aspect: f64,
    /// La marge de l'ombre et le liseré, autour de la vidéo.
    inset: f64,
    /// Les avis de taille d'AppKit (retirés avec la fenêtre).
    _watch: SizeWatch,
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
    /// sortie de mpv suit) ; `on_resize_end` : un bord tiré par la main est lâché. Rend aussi la
    /// place VISÉE (son coin), où l'appelant l'anime.
    pub fn adopt(
        anchor: &WindowAnchor,
        main_view: &NSView,
        start: PipStart,
        on_resize: Box<dyn Fn(NSSize)>,
        on_resize_end: Box<dyn Fn()>,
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
        // Les bords se tirent. Posé par la file, hors de la mise à jour de GPUI (défaut E-1), et
        // AVANT la première place : le masque ne change pas la taille (contenu pleine fenêtre).
        let resizable = panel.clone();
        ops.run(move || resizable.setStyleMask(resizable.styleMask() | NSWindowStyleMask::Resizable));
        let watch = SizeWatch::start(&panel, host.view_retained(), on_resize, on_resize_end);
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

    /// La zone du mode (repère des règles) et la part que le PiP peut en prendre : la fenêtre
    /// principale (ancré), l'écran visible (flottant).
    fn zone(&self, mode: PipMode, mtm: MainThreadMarker) -> (Box2, f64) {
        let area = match mode {
            PipMode::Docked => self.main.contentRectForFrameRect(self.main.frame()),
            PipMode::Floating => self
                .main
                .screen()
                .map(|s| s.visibleFrame())
                .unwrap_or(self.main.frame()),
        };
        (
            to_rules(area, primary_height(mtm)),
            rules::max_share(mode == PipMode::Docked),
        )
    }

    /// Ancré ou flottant, et sa taille (bornée par la part permise de la zone) : la place VISÉE,
    /// que l'appelant pose d'un coup ou anime (`video/pip_motion.rs`).
    pub fn retarget(&mut self, mode: PipMode, size: (f64, f64)) -> Box2 {
        let Some(mtm) = MainThreadMarker::new() else {
            return self.current();
        };
        let (area, share) = self.zone(mode, mtm);
        let (w, h) = rules::window_size(size.0, size.1, self.aspect, &area, share);
        // La fenêtre est la vidéo et son cadre.
        let frame = 2.0 * self.inset;
        let (w, h) = (w + frame, h + frame);
        let target = if self.mode == mode && self.panel.isVisible() {
            rules::resize_in_place(&self.current(), w, h, &area)
        } else {
            rules::corner_placement(w, h, &area)
        };
        // Un bord tiré par la main : AppKit tient le ratio et les bornes communes (une place
        // posée par `setFrame:display:` — une image d'animation — n'y est pas soumise).
        let limits = rules::width_limits(self.aspect, &area, share);
        let aspect = rules::safe_aspect(self.aspect);
        self.panel.setContentAspectRatio(NSSize::new(w, h));
        self.panel
            .setMinSize(NSSize::new(limits.min + frame, limits.min / aspect + frame));
        self.panel
            .setMaxSize(NSSize::new(limits.max + frame, limits.max / aspect + frame));
        if self.mode != mode {
            self.mode = mode;
            self.start_mode(mode);
        }
        target
    }

    /// Un bord tiré par la main est lâché : la place au ratio EXACT de l'image (AppKit tient
    /// celui de la FENÊTRE, cadre compris : l'image dérive de quelques points pendant le geste),
    /// dans les bornes. Ancrée, elle regagne son coin de l'application ; flottante, le coin le plus
    /// proche du bord de l'écran reste où la main l'a laissé.
    pub fn settle_after_resize(&mut self) -> Box2 {
        let (width, _) = self.video_size();
        let target = self.retarget(self.mode, (width, 0.0));
        match (self.mode, MainThreadMarker::new()) {
            (PipMode::Docked, Some(mtm)) => {
                rules::corner_placement(target.width, target.height, &self.zone(PipMode::Docked, mtm).0)
            }
            _ => target,
        }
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

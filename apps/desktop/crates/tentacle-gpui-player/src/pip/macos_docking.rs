//! Le PiP ANCRÉ de macOS : une fenêtre FILLE de la fenêtre de l'application
//! (`addChildWindow:ordered:`). C'est le SERVEUR DE FENÊTRES qui la déplace avec elle, image pour
//! image ; elle reste juste au-dessus d'elle (jamais devant les autres applications), part avec
//! elle quand elle est réduite et change de bureau avec elle.
//!
//! K-8 (04/12/2026, « le PiP ne reste pas attaché à l'app ») : jusque-là il la SUIVAIT par les
//! avis d'AppKit (`NSWindowDidMoveNotification`), qui n'arrivent qu'aux pauses et à la fin d'un
//! glisser de fenêtre — le PiP restait en arrière puis sautait ; et la bande de titre invisible de
//! sa fenêtre laissait AppKit l'emporter hors de l'application (`app_owns_titlebar_drag`,
//! `video/pip_link.rs`). Les avis ne servent plus qu'à REPOSER la carte à sa place retenue quand
//! la zone de la page change (fenêtre redimensionnée, sortie de réduction) : `macos_docked.rs`.
//! Ils n'arrivent jamais dans une mise à jour de GPUI (il diffère lui-même ses gestes de fenêtre) ;
//! la PREMIÈRE apparition passe par la file `macos_ops.rs`, après la place de départ (défaut E-1).
//!
//! Défaut P-iP-1 (15/11) : attachée quand la principale n'était pas sur le Space actif (l'app
//! derrière, Damien sur une app en plein écran), AppKit RÉDUISAIT la principale ~2 s après. La
//! fenêtre n'est donc attachée que si la principale est sur le Space actif ; sinon elle attend
//! qu'elle y revienne (changement de Space), cachée.

use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPanel, NSWindow, NSWindowOrderingMode, NSWorkspace};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol, NSString};

use super::macos_docked::{DockState, page_zone};
use super::macos_geometry::{primary_height, to_appkit};
use super::macos_ops::PanelOps;

type Observer = Retained<ProtocolObject<dyn NSObjectProtocol>>;

/// Les observateurs de l'ancrage : retirés quand il prend fin (mode flottant, fermeture), et la
/// fenêtre PiP détachée de la principale.
pub(super) struct Docking {
    pair: Pair,
    app_center: Vec<Observer>,
    workspace_center: Vec<Observer>,
}

/// Les deux fenêtres, et la place de la carte dans la principale.
#[derive(Clone)]
struct Pair {
    panel: Retained<NSPanel>,
    main: Retained<NSWindow>,
    dock: Rc<DockState>,
    ops: PanelOps,
}

impl Pair {
    /// La fenêtre PiP est-elle la fille de la principale ?
    fn attached(&self) -> bool {
        self.panel.parentWindow().is_some_and(|parent| parent == self.main)
    }

    /// Attache le PiP à la principale (et le montre), seulement si elle est là (pas réduite, sur
    /// le Space actif) — jamais ailleurs que sur l'écran où elle se trouve.
    fn show(&self) {
        if self.main.isMiniaturized() || !self.main.isVisible() || !self.main.isOnActiveSpace() {
            return;
        }
        if !self.attached() {
            // Au niveau de sa mère : une fille n'est rangée au-dessus d'elle que dans son niveau.
            self.panel.setLevel(self.main.level());
            // SAFETY : fil principal, deux fenêtres vivantes ; détachée dans `detach` avant la fin
            // de l'ancrage.
            unsafe {
                self.main
                    .addChildWindow_ordered(&self.panel, NSWindowOrderingMode::Above)
            };
        }
        if !self.panel.isVisible() {
            self.panel
                .orderWindow_relativeTo(NSWindowOrderingMode::Above, self.main.windowNumber());
        }
    }

    fn detach(&self) {
        if self.attached() {
            // La fenêtre reste à l'écran, à sa place.
            self.main.removeChildWindow(&self.panel);
        }
    }

    /// Repose la carte à sa place retenue dans la zone de la page, à sa largeur voulue (bornée).
    fn place(&self) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let ph = primary_height(mtm);
        let zone = page_zone(&self.main, ph);
        let frame = to_appkit(&self.dock.placed(&zone, self.dock.card(&zone)), ph);
        if self.ops.frame() != frame {
            self.panel.setFrame_display(frame, true);
        }
    }

    /// Montre le PiP au tour suivant, APRÈS les places déjà demandées.
    fn show_after(&self) {
        let pair = self.clone();
        self.ops.run(move || pair.show());
    }
}

fn observe(center: &NSNotificationCenter, name: &str, object: Option<&NSWindow>, act: impl Fn() + 'static) -> Observer {
    let block = RcBlock::new(move |_n: NonNull<NSNotification>| act());
    let name = NSString::from_str(name);
    let object = object.map(|window| window as &objc2::runtime::AnyObject);
    unsafe { center.addObserverForName_object_queue_usingBlock(Some(&name), object, None, &block) }
}

impl Docking {
    /// Ancre `panel` à `main` et le montre (s'il y a lieu), au tour suivant : après sa place.
    pub(super) fn start(
        ops: &PanelOps,
        panel: &Retained<NSPanel>,
        main: &Retained<NSWindow>,
        dock: Rc<DockState>,
    ) -> Self {
        let pair = Pair {
            panel: panel.clone(),
            main: main.clone(),
            dock,
            ops: ops.clone(),
        };
        let center = NSNotificationCenter::defaultCenter();
        let mut app_center = Vec::new();
        // La zone de la page change : la carte y reprend sa place. (Un simple déplacement de la
        // principale emporte sa fille ; l'avis ne sert alors qu'à une fenêtre PiP pas encore attachée.)
        for name in ["NSWindowDidMoveNotification", "NSWindowDidResizeNotification"] {
            let pair = pair.clone();
            app_center.push(observe(&center, name, Some(main), move || pair.place()));
        }
        // Réduite, la principale emporte sa fille ; une fenêtre PiP pas encore attachée s'efface.
        let hide = pair.clone();
        app_center.push(observe(
            &center,
            "NSWindowDidMiniaturizeNotification",
            Some(main),
            move || {
                if !hide.attached() {
                    hide.panel.orderOut(None);
                }
            },
        ));
        let back = pair.clone();
        app_center.push(observe(
            &center,
            "NSWindowDidDeminiaturizeNotification",
            Some(main),
            move || {
                back.place();
                back.show();
            },
        ));
        // La principale revient sur le Space actif : le PiP qui attendait se pose.
        let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
        let arrive = pair.clone();
        let workspace_center = vec![observe(
            &workspace,
            "NSWorkspaceActiveSpaceDidChangeNotification",
            None,
            move || {
                if !arrive.panel.isVisible() {
                    arrive.place();
                    arrive.show();
                }
            },
        )];
        pair.show_after();
        Self {
            pair,
            app_center,
            workspace_center,
        }
    }
}

impl Drop for Docking {
    fn drop(&mut self) {
        self.pair.detach();
        let remove = |center: &NSNotificationCenter, observers: &mut Vec<Observer>| {
            for observer in observers.drain(..) {
                let any: &objc2::runtime::AnyObject = (*observer).as_ref();
                unsafe { center.removeObserver(any) };
            }
        };
        remove(&NSNotificationCenter::defaultCenter(), &mut self.app_center);
        remove(
            &NSWorkspace::sharedWorkspace().notificationCenter(),
            &mut self.workspace_center,
        );
    }
}

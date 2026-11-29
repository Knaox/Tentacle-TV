//! Le PiP ANCRÉ de macOS : devant l'application SANS en être une fenêtre fille — l'ancrage de la
//! coquille CEF (`compositor_pip_window_mac.mm`, `startDocking`). Application active (la
//! principale ou le PiP au focus) : niveau « floating » ; sinon niveau normal, juste au-dessus de
//! la principale. Principale réduite : le PiP part avec elle et revient avec elle ; elle bouge ou
//! change de taille : le PiP se recale dans son coin, sur le champ (ces avis d'AppKit n'arrivent
//! jamais dans une mise à jour de GPUI : il diffère lui-même ses gestes de fenêtre). La PREMIÈRE
//! apparition passe par la file `macos_ops.rs`, après la place de départ (défaut E-1).
//!
//! Défaut P-iP-1 (15/11) : en fenêtre FILLE, ouvrir le PiP quand la principale n'est pas sur le
//! Space actif (l'app derrière, Damien sur une app en plein écran) faisait RÉDUIRE la principale
//! par AppKit ~2 s après — le PiP partait avec elle, et sa dé-réduction faisait passer l'app
//! devant. Ici le PiP ne se pose que si la principale est sur le Space actif ; sinon il attend
//! qu'elle y revienne (changement de Space).

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSApplication, NSFloatingWindowLevel, NSNormalWindowLevel, NSPanel, NSWindow, NSWindowOrderingMode, NSWorkspace,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol, NSOperationQueue, NSString};

use super::macos_geometry::{primary_height, to_appkit, to_rules};
use super::macos_ops::PanelOps;
use super::rules;

type Observer = Retained<ProtocolObject<dyn NSObjectProtocol>>;

/// Les observateurs de l'ancrage : retirés quand il prend fin (mode flottant, fermeture).
pub(super) struct Docking {
    app_center: Vec<Observer>,
    workspace_center: Vec<Observer>,
}

/// Les deux fenêtres, et si l'app tourne en arrière-plan (bancs : jamais au niveau « floating »).
#[derive(Clone)]
struct Pair {
    panel: Retained<NSPanel>,
    main: Retained<NSWindow>,
    behind: bool,
    ops: PanelOps,
}

impl Pair {
    /// Montre le PiP au-dessus de la principale, seulement si elle est là (pas réduite, sur le
    /// Space actif) — jamais ailleurs que sur l'écran où elle se trouve.
    fn show(&self) {
        if self.main.isMiniaturized() || !self.main.isVisible() || !self.main.isOnActiveSpace() {
            return;
        }
        self.panel
            .orderWindow_relativeTo(NSWindowOrderingMode::Above, self.main.windowNumber());
        self.level();
    }

    /// Le niveau : « floating » quand l'app est active et que l'une des deux fenêtres a le focus.
    fn level(&self) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let active = !self.behind
            && NSApplication::sharedApplication(mtm).isActive()
            && (self.main.isKeyWindow() || self.panel.isKeyWindow());
        if active {
            self.panel.setLevel(NSFloatingWindowLevel);
        } else {
            self.panel.setLevel(NSNormalWindowLevel);
            if self.panel.isVisible() {
                self.panel
                    .orderWindow_relativeTo(NSWindowOrderingMode::Above, self.main.windowNumber());
            }
        }
    }

    /// Recale le PiP dans le coin de la principale, à sa taille actuelle.
    fn place(&self) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let ph = primary_height(mtm);
        let area = to_rules(self.main.contentRectForFrameRect(self.main.frame()), ph);
        let size = self.ops.frame().size;
        let target = rules::corner_placement(size.width, size.height, &area);
        self.panel.setFrame_display(to_appkit(&target, ph), true);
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

/// Le focus passe d'une fenêtre à l'autre en deux temps : le niveau se relit une fois fini.
fn later(pair: &Pair) -> impl Fn() + 'static {
    let pair = pair.clone();
    move || {
        let pair = pair.clone();
        let block = RcBlock::new(move || pair.level());
        // Le bloc ne lit que des fenêtres du fil principal, sur la file principale.
        unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
    }
}

impl Docking {
    /// Ancre `panel` à `main` et le montre (s'il y a lieu), au tour suivant : après sa place.
    pub(super) fn start(ops: &PanelOps, panel: &Retained<NSPanel>, main: &Retained<NSWindow>, behind: bool) -> Self {
        let pair = Pair {
            panel: panel.clone(),
            main: main.clone(),
            behind,
            ops: ops.clone(),
        };
        let center = NSNotificationCenter::defaultCenter();
        let mut app_center = Vec::new();
        for name in ["NSWindowDidMoveNotification", "NSWindowDidResizeNotification"] {
            let pair = pair.clone();
            app_center.push(observe(&center, name, Some(main), move || pair.place()));
        }
        let hide = pair.clone();
        app_center.push(observe(
            &center,
            "NSWindowDidMiniaturizeNotification",
            Some(main),
            move || hide.panel.orderOut(None),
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
        for window in [main as &NSWindow, panel as &NSWindow] {
            for name in ["NSWindowDidBecomeKeyNotification", "NSWindowDidResignKeyNotification"] {
                app_center.push(observe(&center, name, Some(window), later(&pair)));
            }
        }
        for name in [
            "NSApplicationDidBecomeActiveNotification",
            "NSApplicationDidResignActiveNotification",
        ] {
            app_center.push(observe(&center, name, None, later(&pair)));
        }
        // La principale revient sur le Space actif : le PiP qui attendait se pose.
        let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
        let arrive = pair.clone();
        let workspace_center = vec![observe(
            &workspace,
            "NSWorkspaceActiveSpaceDidChangeNotification",
            None,
            move || {
                if !arrive.panel.isVisible() {
                    arrive.show();
                }
            },
        )];
        pair.show_after();
        Self {
            app_center,
            workspace_center,
        }
    }
}

impl Drop for Docking {
    fn drop(&mut self) {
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

//! L-2, côté lecteur : la page sous le PiP ne sent rien du pointeur (règle et raisons :
//! `pip/cover.rs`). La scène dit la fenêtre de l'application à la réduction ; le lecteur y renvoie
//! « le pointeur n'est plus chez toi » quand il entre dans le PiP, la fait redessiner quand le PiP
//! bouge (son cache suit), et dit où le cacher.

use std::cell::Cell;

use gpui::{AnyWindowHandle, App, Bounds, Modifiers, MouseMoveEvent, Pixels, PlatformInput, Window, point, px};

use super::player::Player;

thread_local! {
    /// La fenêtre de l'application, dite par la scène à la réduction (une seule fenêtre principale).
    static PAGE: Cell<Option<AnyWindowHandle>> = const { Cell::new(None) };
}

impl Player {
    /// La scène réduit la lecture depuis cette fenêtre : la page à qui le PiP rend le pointeur.
    pub fn set_pip_page(window: &Window) {
        PAGE.with(|page| page.set(Some(window.window_handle())));
    }

    /// Le pointeur entre dans le PiP : un mouvement factice, loin dehors, dit à la page qu'il n'est
    /// plus chez elle (comme `pip/view_pull.rs` le dit au PiP qu'il quitte). Après la mise à jour en
    /// cours : la fenêtre de la page ne se prête pas pendant celle d'une autre.
    pub(crate) fn release_page_pointer(cx: &mut App) {
        let Some(page) = PAGE.with(Cell::get) else { return };
        let gone = PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(-10_000.0), px(-10_000.0)),
            pressed_button: None,
            modifiers: Modifiers::default(),
        });
        cx.defer(move |cx| {
            let _ = page.update(cx, |_, window, cx| {
                window.dispatch_event(gone, cx);
            });
        });
    }

    /// Le PiP rend la lecture à l'application (« Revenir au lecteur », double clic, I) ou s'y range :
    /// la fenêtre de l'application revient au premier plan, même réduite dans le Dock ou la barre
    /// des tâches pendant que le PiP détaché jouait seul (retour de Damien du 06/12). GPUI la fait
    /// ressortir (`makeKeyAndOrderFront` sous macOS, `SW_RESTORE` sous Windows) ; l'app passe devant
    /// les autres, le PiP ne l'activant pas.
    pub(crate) fn raise_page(cx: &mut App) {
        // Un banc en arrière-plan ne passe jamais devant l'utilisateur.
        if crate::hooks::background() {
            return;
        }
        let Some(page) = PAGE.with(Cell::get) else { return };
        cx.activate(true);
        cx.defer(move |cx| {
            let _ = page.update(cx, |_, window, _| window.activate_window());
        });
    }

    /// Le PiP a bougé ou changé de taille : la page redessine son cache à la nouvelle place.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) fn refresh_page(cx: &mut App) {
        let Some(page) = PAGE.with(Cell::get) else { return };
        cx.defer(move |cx| {
            let _ = page.update(cx, |_, window, _| window.refresh());
        });
    }

    /// Où la page cache le PiP (points, dans la fenêtre de l'application). macOS seulement : sous
    /// Wayland le compositeur ne remet le pointeur qu'à la surface du dessus, et Windows n'a pas été
    /// éprouvé.
    pub fn pip_cover(&self) -> Option<Bounds<Pixels>> {
        #[cfg(target_os = "macos")]
        {
            let b = self.inner.pip.as_ref()?.cover_in_page()?;
            Some(Bounds::new(
                point(px(b.x as f32), px(b.y as f32)),
                gpui::size(px(b.width as f32), px(b.height as f32)),
            ))
        }
        #[cfg(not(target_os = "macos"))]
        None
    }
}

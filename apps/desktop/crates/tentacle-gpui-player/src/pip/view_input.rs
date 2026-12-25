//! Les GESTES de la fenêtre PiP hors de ses boutons : un appui sur l'image (glisser la fenêtre ;
//! ancrée, porter la carte — double clic : revenir au lecteur), la molette (la taille), Espace
//! (pause), I (revenir au lecteur). Chacun part au lecteur par le canal de la vue.

use gpui::{Context, KeyDownEvent, MouseDownEvent, Pixels, ScrollDelta, ScrollEvent, Size, Window};

use super::geometry::{wheel_factor, wheel_lines};
use super::view::PipView;
use super::{PipAction, PipSignal};

impl PipView {
    /// La taille de ce que la vue dessine : sa fenêtre — sous Linux, ancrée, sa carte dans le
    /// popup qui couvre la fenêtre de l'application.
    pub(super) fn face_size(&self, window: &Window) -> Size<Pixels> {
        #[cfg(target_os = "linux")]
        if let Some(card) = self.card.bounds {
            return card.size;
        }
        window.viewport_size()
    }

    /// Le pointeur entre dans la fenêtre ou en sort : les commandes paraissent ou s'effacent ;
    /// entré, la page dessous lâche son survol (L-2, `cover.rs`).
    pub(super) fn on_hover_changed(&mut self, hovered: &bool, _: &mut Window, cx: &mut Context<Self>) {
        self.hovered = *hovered;
        if *hovered {
            self.signal(PipSignal::PointerIn);
        }
        cx.notify();
    }

    pub(super) fn on_surface_down(&mut self, event: &MouseDownEvent, window: &mut Window, _: &mut Context<Self>) {
        if event.click_count >= 2 {
            self.send(PipAction::Restore);
        } else if !self.docked {
            // Flottante : la fenêtre suit la main (ancrée, elle est le coin de l'application).
            // Windows : GPUI n'y mène pas le glisser — la boucle du système, au message suivant.
            #[cfg(windows)]
            if let Some(anchor) = crate::video::surface::WindowAnchor::of(window) {
                super::windows_hooks::begin_drag(anchor.hwnd());
            }
            // Linux : jamais détachée (`rules::detaches`).
            #[cfg(not(any(windows, target_os = "linux")))]
            window.start_window_move();
            #[cfg(target_os = "linux")]
            let _ = window;
        }
        // Ancrée : la main porte la carte DANS la fenêtre de l'application (Linux :
        // `view_carry.rs` ; macOS : `view_hand.rs`).
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if self.docked && event.click_count < 2 {
            self.begin_carry(event.position);
        }
    }

    /// La molette règle la taille : un cran de souris (des LIGNES — 3 par cran sous Linux et
    /// Windows, un peu moins d'une sous macOS) ou le mouvement continu d'un pavé tactile (des
    /// points) ; Ctrl (un pincement) va trois fois plus vite. GPUI compte positif vers le HAUT.
    pub(super) fn on_wheel(&mut self, event: &ScrollEvent, window: &mut Window, _: &mut Context<Self>) {
        let up = match event.delta {
            ScrollDelta::Lines(_) => wheel_lines(f64::from(window.wheel_lines(event).y)),
            ScrollDelta::Pixels(points) => f64::from(f32::from(points.y)),
        };
        if up != 0.0 {
            self.signal(PipSignal::Wheel(wheel_factor(-up, event.modifiers.control)));
        }
    }

    pub(super) fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) {
        if event.is_held {
            return;
        }
        match event.keystroke.key.as_str() {
            "space" => self.send(PipAction::TogglePlay),
            // I : revenir au lecteur, comme depuis l'application (`stage/pip/keys.rs`).
            "i" if !event.keystroke.modifiers.modified() => self.send(PipAction::Restore),
            _ => {}
        }
    }
}

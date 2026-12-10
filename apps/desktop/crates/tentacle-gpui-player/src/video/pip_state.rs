//! Ce que la fenêtre PiP montre et ce qu'en lisent les bancs : le titre (un épisode enchaîné dans
//! la fenêtre), la largeur du dernier PiP fermé, un bouton pressé par son canal, son rendu et son
//! cadre à l'écran.

use gpui::Context;

use crate::pip::{PipAction, PipSignal};

use super::player::Player;

impl Player {
    /// Bancs : un bouton de la fenêtre PiP, pressé par son canal (comme le fait la fenêtre).
    pub fn pip_press(&mut self, action: PipAction, _cx: &mut Context<Self>) {
        let _ = self.pip_tx.unbounded_send(PipSignal::Action(action));
    }

    /// Bancs : un cran de molette sur la fenêtre PiP (le facteur de taille, `geometry::wheel_factor`).
    #[cfg(feature = "bench")]
    pub fn pip_wheel(&mut self, factor: f64) {
        let _ = self.pip_tx.unbounded_send(PipSignal::Wheel(factor));
    }

    /// Le titre montré par la fenêtre PiP (un épisode enchaîné dans la fenêtre).
    pub fn set_pip_title(&mut self, title: String, poster: Option<String>, cx: &mut Context<Self>) {
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |view, _, cx| {
                if view.title.as_ref() != title || view.poster != poster {
                    view.title = title.into();
                    view.poster = poster;
                    cx.notify();
                }
            });
        }
    }

    /// La largeur de vidéo du dernier PiP fermé (la scène la reprend au suivant).
    pub fn last_pip_width(&self) -> Option<f64> {
        self.last_pip_width
    }

    /// Bancs : la fenêtre PiP rendue hors écran (ce que GPUI y dessine — la vidéo, couche dessous,
    /// n'y est pas). Fonction `bench` seulement (`Window::render_to_image` est du `test-support`).
    #[cfg(feature = "bench")]
    pub fn pip_render(&mut self, cx: &mut Context<Self>) -> Option<image::RgbaImage> {
        let handle = self.pip_window?;
        handle
            .update(cx, |_, window, _| window.render_to_image().ok())
            .ok()
            .flatten()
    }

    /// Bancs : la fenêtre PiP DESSINÉE (une image produite, ses zones de saisie posées) — une
    /// fenêtre occultée (un banc derrière les autres) n'en dessine aucune d'elle-même.
    #[cfg(feature = "bench")]
    pub fn pip_draw(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.pip_window {
            let _ = gpui::AnyWindowHandle::from(handle).update(cx, |_, window, cx| window.draw(cx).clear(cx));
        }
    }

    /// Bancs : un évènement de souris remis à la fenêtre PiP par la distribution de GPUI, comme le
    /// ferait la plateforme (repère de la fenêtre PiP, en points). `false` : pas de fenêtre PiP.
    #[cfg(feature = "bench")]
    pub fn pip_input(&mut self, input: gpui::PlatformInput, cx: &mut Context<Self>) -> bool {
        let Some(handle) = self.pip_window else { return false };
        // Par la fenêtre SEULE (sa vue n'est pas empruntée : ses écoutes la mettent à jour).
        gpui::AnyWindowHandle::from(handle)
            .update(cx, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .is_ok()
    }

    /// Bancs (Linux) : le mode de la fenêtre PiP ouverte — ancrée dans la fenêtre de l'application,
    /// ou flottante (la superposition).
    #[cfg(target_os = "linux")]
    pub fn pip_mode(&self) -> Option<crate::contract::PipMode> {
        self.inner.pip.as_ref().map(|pip| pip.mode())
    }

    /// Bancs (macOS) : l'état de la fenêtre PiP — cadre, zone de la page, fille de l'application,
    /// bords tirables, place retenue.
    #[cfg(all(target_os = "macos", feature = "bench"))]
    pub fn pip_mac_state(&self) -> Option<serde_json::Value> {
        self.inner.pip.as_ref().map(|pip| pip.bench_state())
    }

    /// Bancs (macOS) : le pointeur « à l'écran » que lisent les gestes du PiP (repère des règles).
    #[cfg(all(target_os = "macos", feature = "bench"))]
    pub fn pip_fake_pointer(&mut self, at: Option<(f64, f64)>) {
        crate::pip::set_fake_pointer(at);
    }

    /// Bancs (macOS) : la fenêtre de l'application à l'écran, derrière toutes les autres.
    #[cfg(all(target_os = "macos", feature = "bench"))]
    pub fn main_behind(&mut self, at: (f64, f64)) -> Option<()> {
        let view = self.inner.host.main_view()?;
        crate::pip::main_behind(&view, at)
    }

    /// Bancs (macOS) : la fenêtre de l'application déplacée et redimensionnée comme par la main.
    #[cfg(all(target_os = "macos", feature = "bench"))]
    pub fn reframe_main(&mut self, dx: f64, dy: f64, dw: f64, dh: f64) -> Option<[f64; 4]> {
        let view = self.inner.host.main_view()?;
        crate::pip::reframe_main(&view, dx, dy, dw, dh)
    }

    /// Bancs : le cadre de la fenêtre PiP à l'écran (x, y, largeur, hauteur), si elle est ouverte.
    pub fn pip_frame(&self) -> Option<(f64, f64, f64, f64)> {
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        return self.inner.pip.as_ref().map(|pip| pip.frame());
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        None
    }
}

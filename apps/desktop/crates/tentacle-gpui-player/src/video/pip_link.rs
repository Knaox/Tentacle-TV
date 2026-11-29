//! Le lecteur et sa fenêtre PiP : une fenêtre GPUI (`pip::PipView`, le cadre et les boutons de la
//! référence) sous laquelle la couche vidéo est PRÊTÉE puis rendue ; mpv suit seulement la nouvelle
//! taille de sa sortie. Les gestes de la fenêtre reviennent par un canal, relu par une tâche de
//! l'entité (jamais un rappel qui toucherait GPUI en plein milieu d'une mise à jour).
// Linux : le PiP est à venir ; ce qui ne sert qu'à lui n'y est pas encore relié.
#![cfg_attr(not(any(target_os = "macos", windows)), allow(unused_imports, dead_code))]

use futures_channel::mpsc::UnboundedSender;
use gpui::{
    AppContext as _, Bounds, Context, SharedString, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind,
    WindowOptions, point, px, size,
};

use crate::contract::{PipMode, PipRequest, PlayerNotice, SeekMode};
use crate::pip::geometry::{RESIZE_MS, SHRINK_MS};
use crate::pip::{PipAction, PipLabels, PipSignal, PipView};

use super::inner::Inner;
use super::pip_motion::AfterMotion;
use super::player::Player;

impl Inner {
    /// Le ratio de l'image en lecture (16:9 sans réponse de mpv).
    pub(crate) fn picture_aspect(&self) -> f64 {
        self.shadow
            .video
            .as_ref()
            .filter(|v| v.width > 0 && v.height > 0)
            .map(|v| v.width as f64 / v.height as f64)
            .unwrap_or(16.0 / 9.0)
    }

    /// Fait de la fenêtre GPUI `window` la fenêtre PiP et lui prête la couche vidéo ; rend la
    /// place visée (la fenêtre est posée sur l'image du lecteur, d'où elle part).
    #[cfg(target_os = "macos")]
    fn adopt_pip(
        &mut self,
        window: &gpui::Window,
        request: PipRequest,
        tx: &UnboundedSender<PipSignal>,
    ) -> Option<crate::pip::rules::Box2> {
        let main_view = self.host.main_view()?;
        let anchor = super::surface::WindowAnchor::of(window)?;
        let resizes = tx.clone();
        let on_resize = Box::new(move |_size| {
            let _ = resizes.unbounded_send(PipSignal::Resized);
        });
        let inset = crate::pip::geometry::PipFrame::of_platform().inset();
        let size = (request.width, request.height);
        let aspect = self.picture_aspect();
        let slot = self.surface.as_deref().and_then(|surface| surface.frame());
        let from = crate::pip::player_picture(&main_view, slot, aspect, inset);
        let start = crate::pip::PipStart {
            mode: request.mode,
            size,
            aspect,
            inset,
            from,
        };
        let (pip, target) = crate::pip::PipWindow::adopt(&anchor, &main_view, start, on_resize)?;
        let host = (pip.host_view() as *const objc2_app_kit::NSView).cast::<std::ffi::c_void>();
        self.pip = Some(pip);
        if let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(host)) {
            self.set_output_size(px);
        }
        self.update(|s| s.pip_active = true);
        Some(target)
    }

    /// Windows : fait de la fenêtre GPUI `window` la fenêtre PiP et lui prête la couche vidéo
    /// DirectComposition (la même chaîne de mpv, un autre arbre) ; rend la place visée.
    #[cfg(windows)]
    fn adopt_pip(
        &mut self,
        window: &gpui::Window,
        request: PipRequest,
        tx: &UnboundedSender<PipSignal>,
    ) -> Option<crate::pip::rules::Box2> {
        let main = self.host.main_anchor()?;
        let anchor = super::surface::WindowAnchor::of(window)?;
        let resizes = tx.clone();
        let on_resize = Box::new(move || {
            let _ = resizes.unbounded_send(PipSignal::Resized);
        });
        let aspect = self.picture_aspect();
        let slot = self.surface.as_deref().and_then(|surface| surface.frame());
        let start = crate::pip::PipStart {
            mode: request.mode,
            size: (request.width, request.height),
            aspect,
            from: crate::pip::player_picture(main.hwnd(), slot, aspect),
        };
        let (pip, target) = crate::pip::PipWindow::adopt(&anchor, &main, start, on_resize)?;
        let host = pip.host_hwnd();
        self.pip = Some(pip);
        if let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(host)) {
            self.set_output_size(px);
        }
        self.update(|s| s.pip_active = true);
        Some(target)
    }

    /// Rend la vidéo à la fenêtre principale. `restore` : l'utilisateur veut revenir au lecteur.
    pub(crate) fn exit_pip(&mut self, restore: bool) {
        #[cfg(any(target_os = "macos", windows))]
        {
            let Some(pip) = self.pip.take() else { return };
            if let Some(surface) = self.surface.as_deref_mut() {
                surface.reclaim();
                let px = surface.pixel_size();
                self.set_output_size(px);
            }
            drop(pip); // la fenêtre s'efface APRÈS le retour de la couche
            self.update(|s| s.pip_active = false);
            self.notice(PlayerNotice::PipClosed { restore });
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = restore;
    }
}

impl Player {
    /// Réduit la lecture dans sa fenêtre PiP (ou change son mode et sa taille). La lecture et le HDR
    /// sont gardés : la couche change seulement de fenêtre.
    pub fn enter_pip(&mut self, request: PipRequest, labels: &PipLabels, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "macos", windows))]
        {
            let open = self.inner.pip.as_mut();
            if let Some(target) = open.map(|pip| pip.retarget(request.mode, (request.width, request.height))) {
                self.animate_pip(target, SHRINK_MS, AfterMotion::Nothing, cx);
                return;
            }
            if self.inner.surface.is_none() {
                return; // rien d'ouvert : rien à montrer en petit
            }
            let snapshot = crate::pip::PipSnapshot::of(self.state());
            let tx = self.pip_tx.clone();
            let title = SharedString::from(labels.title.clone());
            let docked = request.mode == PipMode::Docked;
            // Une fenêtre qui naît cachée, à la bonne taille : sa place est posée par l'ancrage.
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.0), px(0.0)),
                    size(px(request.width as f32), px(request.height as f32)),
                ))),
                titlebar: None,
                focus: false,
                show: false,
                kind: WindowKind::PopUp,
                is_movable: true,
                is_resizable: true,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                ..WindowOptions::default()
            };
            let signals = tx.clone();
            let opened = cx.open_window(options, move |_, cx| {
                cx.new(|cx| PipView::new(snapshot, signals, title, docked, cx))
            });
            let Ok(handle) = opened else { return };
            let adopted = handle
                .update(cx, |_, window, _| self.inner.adopt_pip(window, request, &tx))
                .ok()
                .flatten();
            match adopted {
                Some(target) => {
                    self.pip_window = Some(handle);
                    // Réduire : l'image entre dans son coin.
                    self.animate_pip(target, SHRINK_MS, AfterMotion::Nothing, cx);
                }
                None => close_window(handle, cx),
            }
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = (request, labels);
        self.publish(cx);
    }

    /// Ferme le PiP : la vidéo revient à sa place dans la fenêtre principale.
    pub fn exit_pip(&mut self, restore: bool, cx: &mut Context<Self>) {
        // Fermée sur place : sa largeur est retenue (au retour, `grow_back` l'a prise AVANT de l'agrandir).
        #[cfg(any(target_os = "macos", windows))]
        if let Some(pip) = self.inner.pip.as_ref().filter(|_| !restore) {
            self.last_pip_width = Some(pip.video_size().0);
        }
        self.inner.exit_pip(restore);
        if let Some(handle) = self.pip_window.take() {
            close_window(handle, cx);
        }
        self.publish(cx);
    }

    pub(crate) fn on_pip_signal(&mut self, signal: PipSignal, cx: &mut Context<Self>) {
        match signal {
            PipSignal::Action(PipAction::Restore) => return self.grow_back(cx),
            PipSignal::Action(PipAction::Close) => return self.exit_pip(false, cx),
            PipSignal::Action(PipAction::TogglePlay) => {
                if let Some(core) = &self.inner.core {
                    core.command(0, &["cycle", "pause"]);
                }
            }
            PipSignal::Action(PipAction::Skip(delta)) => {
                let at = self.state().position_seconds.unwrap_or(0.0) + f64::from(delta);
                let end = self.state().duration_seconds.unwrap_or(f64::MAX);
                self.seek(at.clamp(0.0, end), SeekMode::Exact);
            }
            PipSignal::Action(PipAction::SetDocked(docked)) => self.retarget_pip(Some(docked), 1.0, cx),
            PipSignal::Wheel(factor) => self.retarget_pip(None, factor, cx),
            PipSignal::Resized => self.pip_resized(cx),
        }
        self.publish(cx);
    }

    /// Un autre mode (épingler, détacher) ou une autre taille (molette) : la même largeur de vidéo,
    /// multipliée par `factor`, bornée par le mode.
    fn retarget_pip(&mut self, docked: Option<bool>, factor: f64, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "macos", windows))]
        if let Some(pip) = self.inner.pip.as_mut() {
            let mode = match docked {
                Some(true) => PipMode::Docked,
                Some(false) => PipMode::Floating,
                None => pip.mode(),
            };
            let (width, _) = pip.video_size();
            let target = pip.retarget(mode, (width * factor, 0.0));
            let ms = if docked.is_some() { SHRINK_MS } else { RESIZE_MS };
            self.animate_pip(target, ms, AfterMotion::Nothing, cx);
            if let Some(handle) = &self.pip_window {
                let _ = handle.update(cx, |view, _, cx| {
                    view.docked = mode == PipMode::Docked;
                    cx.notify();
                });
            }
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = (docked, factor, cx);
    }

    /// Windows : la fenêtre principale a bougé ou changé de taille ; ancré, le PiP la suit (comme
    /// `Session::hostChanged` de la coquille), sauf pendant un geste ou une animation.
    pub fn pip_follow_main(&mut self) {
        #[cfg(windows)]
        if let Some(pip) = self.inner.pip.as_mut() {
            pip.follow_main();
        }
    }

    /// Bancs : un bouton de la fenêtre PiP, pressé par son canal (comme le fait la fenêtre).
    pub fn pip_press(&mut self, action: PipAction, _cx: &mut Context<Self>) {
        let _ = self.pip_tx.unbounded_send(PipSignal::Action(action));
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

    /// Bancs : le cadre de la fenêtre PiP à l'écran (x, y, largeur, hauteur), si elle est ouverte.
    pub fn pip_frame(&self) -> Option<(f64, f64, f64, f64)> {
        #[cfg(any(target_os = "macos", windows))]
        return self.inner.pip.as_ref().map(|pip| pip.frame());
        #[cfg(not(any(target_os = "macos", windows)))]
        None
    }
}

/// Ferme la fenêtre PiP par GPUI, après la mise à jour en cours (jamais pendant la sienne).
fn close_window(handle: WindowHandle<PipView>, cx: &mut Context<Player>) {
    cx.defer(move |cx| {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    });
}

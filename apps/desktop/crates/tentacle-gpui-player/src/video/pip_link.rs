//! Le lecteur et sa fenêtre PiP : une fenêtre GPUI (`pip::PipView`, le cadre et les boutons de la
//! référence) sous laquelle la couche vidéo est PRÊTÉE puis rendue ; mpv suit seulement la nouvelle
//! taille de sa sortie. Les gestes de la fenêtre reviennent par un canal, relu par une tâche de
//! l'entité (jamais un rappel qui toucherait GPUI en plein milieu d'une mise à jour).
// Linux : ses fenêtres et son prêt sont à part (`pip_linux.rs`) ; ce qui ne sert qu'à macOS et
// Windows n'y est pas relié.
#![cfg_attr(not(any(target_os = "macos", windows)), allow(unused_imports, dead_code))]

#[cfg(windows)]
use futures_channel::mpsc::UnboundedSender;
use gpui::{
    AppContext as _, Bounds, Context, SharedString, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind,
    WindowOptions, point, px, size,
};

use crate::contract::{PipMode, PipRequest, PlayerNotice, SeekMode};
use crate::pip::geometry::SHRINK_MS;
use crate::pip::{PipAction, PipLabels, PipSignal, PipView};

use super::inner::Inner;
use super::pip_motion::AfterMotion;
use super::player::Player;

/// macOS : la carte ancrée portée dans l'application, un bord tiré, les bords tirables.
#[cfg(target_os = "macos")]
#[path = "pip_mac.rs"]
mod mac;
/// La taille choisie (molette, bord lâché) et sa largeur retenue.
#[path = "pip_resize.rs"]
mod resize;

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
        let ended = tx.clone();
        let on_resize_end = Box::new(move || {
            let _ = ended.unbounded_send(PipSignal::ResizeEnded);
        });
        let (pip, target) = crate::pip::PipWindow::adopt(&anchor, &main, start, on_resize, on_resize_end)?;
        let host = pip.host_hwnd();
        self.pip = Some(pip);
        if let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(host)) {
            self.set_output_size(px);
        }
        self.update(|s| s.pip_active = true);
        Some(target)
    }

    /// La page du lecteur vient de se redessiner, sa place inchangée. Wayland : une vidéo tenue
    /// par-dessus elle au retour du PiP (`surface::Hold`) reprend sa place, dessous.
    pub(crate) fn slot_seen(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.hold(super::surface::Hold::Seen);
        }
    }

    /// Rend la vidéo à la fenêtre principale. `restore` : l'utilisateur veut revenir au lecteur.
    pub(crate) fn exit_pip(&mut self, restore: bool) {
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        {
            let Some(pip) = self.pip.take() else { return };
            #[cfg(target_os = "linux")]
            if restore {
                self.aim_slot();
            }
            if let Some(surface) = self.surface.as_deref_mut() {
                surface.reclaim();
                // Wayland : de retour au lecteur, la vidéo reste visible par-dessus la page le
                // temps que celle du lecteur se dessine (`Inner::place`) ; fermée, non.
                #[cfg(target_os = "linux")]
                surface.hold(match restore {
                    true => super::surface::Hold::Returning,
                    false => super::surface::Hold::Release,
                });
                let px = surface.pixel_size();
                self.set_output_size(px);
            }
            drop(pip); // la fenêtre s'efface APRÈS le retour de la couche
            self.update(|s| s.pip_active = false);
            self.notice(PlayerNotice::PipClosed { restore });
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = restore;
    }
}

impl Player {
    /// Réduit la lecture dans sa fenêtre PiP (ou change son mode et sa taille). La lecture et le HDR
    /// sont gardés : la couche change seulement de fenêtre.
    pub fn enter_pip(&mut self, request: PipRequest, labels: &PipLabels, cx: &mut Context<Self>) {
        // Linux, vidéo peinte par GPUI (X11) : une carte dans la page, aucune fenêtre (`inpage_pip.rs`).
        #[cfg(target_os = "linux")]
        if self.enter_inpage_pip(&request, labels, cx) {
            return self.publish(cx);
        }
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
                // macOS : sa bande de titre (invisible) n'est PAS à AppKit — il emportait sinon la
                // fenêtre, par son haut, hors de l'application où elle est ancrée (K-8). Flottante,
                // c'est la vue qui mène le glisser (`start_window_move`).
                app_owns_titlebar_drag: true,
                ..WindowOptions::default()
            };
            let signals = tx.clone();
            let opened = cx.open_window(options, move |_, cx| {
                cx.new(|cx| PipView::new(snapshot, signals, title, docked, cx))
            });
            let Ok(handle) = opened else { return };
            // macOS : la place retenue de la carte dans la fenêtre de l'application.
            #[cfg(target_os = "macos")]
            let spot = crate::pip::docked::remembered(cx);
            let adopted = handle
                .update(cx, |_, window, _| {
                    #[cfg(target_os = "macos")]
                    return self.inner.adopt_pip(window, request, &tx, spot);
                    #[cfg(windows)]
                    self.inner.adopt_pip(window, request, &tx)
                })
                .ok()
                .flatten();
            match adopted {
                Some(target) => {
                    self.pip_window = Some(handle);
                    #[cfg(target_os = "macos")]
                    self.push_pip_grips(cx);
                    // Réduire : l'image entre dans son coin.
                    self.animate_pip(target, SHRINK_MS, AfterMotion::Nothing, cx);
                }
                None => close_window(handle, cx),
            }
        }
        // Linux : en superposition, dans le dernier coin choisi (`pip_linux.rs`).
        #[cfg(target_os = "linux")]
        if !self.enter_pip_linux(request, labels, cx) {
            return;
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = (request, labels);
        self.publish(cx);
    }

    /// Ferme le PiP : la vidéo revient à sa place dans la fenêtre principale.
    pub fn exit_pip(&mut self, restore: bool, cx: &mut Context<Self>) {
        #[cfg(target_os = "linux")]
        if self.exit_inpage_pip(restore, cx) {
            return;
        }
        // Fermée sur place : sa largeur est retenue (au retour, `grow_back` l'a prise AVANT de l'agrandir).
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        if let Some(pip) = self.inner.pip.as_ref().filter(|_| !restore) {
            self.last_pip_width = Some(pip.video_size().0);
        }
        // Linux : un changement de taille pas encore posé ne se pose plus (la vidéo rentre).
        #[cfg(target_os = "linux")]
        {
            self.pip_motion = None;
            // Ancrée : la vidéo quitte sa carte avec le dépôt suivant de la fenêtre de l'application.
            self.refresh_pip_host(cx);
        }
        self.inner.exit_pip(restore);
        #[cfg(target_os = "linux")]
        if restore {
            self.lower_soon(cx);
        }
        if let Some(handle) = self.pip_window.take() {
            close_window(handle, cx);
        }
        self.publish(cx);
    }

    pub(crate) fn on_pip_signal(&mut self, signal: PipSignal, cx: &mut Context<Self>) {
        // macOS : le cache de la page suit le PiP (L-2, `pip_cover.rs`).
        #[cfg(target_os = "macos")]
        if matches!(signal, PipSignal::Moved | PipSignal::Resized) {
            Self::refresh_page(cx);
        }
        match signal {
            PipSignal::PointerIn => return Self::release_page_pointer(cx),
            PipSignal::Action(PipAction::Restore) => {
                Self::raise_page(cx);
                return self.grow_back(cx);
            }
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
            PipSignal::Action(PipAction::SetDocked(docked)) => {
                // Rangé dans l'application : elle revient au premier plan (le PiP s'y pose).
                if docked {
                    Self::raise_page(cx);
                }
                self.retarget_pip(Some(docked), 1.0, cx)
            }
            PipSignal::Wheel(factor) => self.retarget_pip(None, factor, cx),
            PipSignal::Resized => self.pip_resized(cx),
            PipSignal::ResizeEnded => self.pip_resize_ended(cx),
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            PipSignal::Carry(x, y) => self.pip_carried(x, y, cx),
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            PipSignal::Dropped => self.pip_dropped(cx),
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            PipSignal::Pull { lead, width, height } => self.pip_pulled(lead, width, height, cx),
            #[cfg(target_os = "linux")]
            PipSignal::Configured(width, height, scale) => self.pip_configured(width, height, scale, cx),
            #[cfg(target_os = "macos")]
            PipSignal::Moved => self.push_pip_grips(cx),
            #[cfg(not(target_os = "linux"))]
            PipSignal::Configured(..) => {}
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            PipSignal::Carry(..) | PipSignal::Dropped | PipSignal::Pull { .. } => {}
            #[cfg(not(target_os = "macos"))]
            PipSignal::Moved => {}
        }
        self.publish(cx);
    }

    /// Windows : la fenêtre principale a bougé ou changé de taille ; ancré, le PiP la suit (comme
    /// `Session::hostChanged` de la coquille), sauf pendant un geste ou une animation.
    pub fn pip_follow_main(&mut self) {
        #[cfg(windows)]
        if let Some(pip) = self.inner.pip.as_mut() {
            pip.follow_main();
        }
    }
}

/// Ferme la fenêtre PiP par GPUI, après la mise à jour en cours (jamais pendant la sienne).
pub(super) fn close_window(handle: WindowHandle<PipView>, cx: &mut Context<Player>) {
    cx.defer(move |cx| {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    });
}

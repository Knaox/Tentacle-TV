//! Le PiP de Linux (Wayland), côté lecteur : la fenêtre naît en SUPERPOSITION dans un coin de
//! l'écran (`pip/linux_window.rs`), la vidéo lui est prêtée ; un glisser franc vers un autre coin
//! la ROUVRE là (la vidéo passe de l'une à l'autre, puis l'ancienne se ferme) ; la taille (molette)
//! change sur place. Pas d'animation : le compositeur pose la fenêtre, rien ne la déplace. Le
//! dernier coin choisi sert au PiP suivant de la session.

use std::cell::Cell;

use gpui::layer_shell::{KeyboardInteractivity, Layer, LayerShellOptions};
use gpui::{
    AppContext as _, Bounds, Context, SharedString, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, point, px, size,
};

use crate::contract::PipRequest;
use crate::pip::rules::{self, Box2};
use crate::pip::{Corner, PipLabels, PipSnapshot, PipView, PipWindow};

use super::inner::Inner;
use super::pip_link::close_window;
use super::player::Player;

thread_local! {
    /// Le coin du dernier PiP de la session (le lecteur, lui, naît à chaque lecture).
    static LAST_CORNER: Cell<Corner> = Cell::new(Corner::default());
}

pub(crate) fn last_corner() -> Corner {
    LAST_CORNER.with(Cell::get)
}

/// L'écran (son rectangle, en points) : celui que GPUI dit principal — le compositeur pose la
/// fenêtre sur l'écran actif, de taille voisine dans les montages courants.
fn screen(cx: &gpui::App) -> Box2 {
    cx.primary_display()
        .map(|display| {
            let b = display.bounds();
            Box2 {
                x: 0.0,
                y: 0.0,
                width: f64::from(f32::from(b.size.width)),
                height: f64::from(f32::from(b.size.height)),
            }
        })
        .filter(|b| b.width > 0.0 && b.height > 0.0)
        .unwrap_or(Box2 {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        })
}

impl Inner {
    /// Fait de `window` (née en superposition) la fenêtre PiP et lui prête la vidéo. `false` : la
    /// vidéo n'a pas pu passer (elle reste où elle était).
    fn adopt_pip_linux(&mut self, window: &gpui::Window, corner: Corner, size: (f64, f64), area: Box2) -> bool {
        let Some(anchor) = super::surface::WindowAnchor::of(window) else {
            return false;
        };
        let pip = PipWindow::adopt(&anchor, corner, size, self.picture_aspect(), area);
        let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(pip.host())) else {
            return false;
        };
        self.set_output_size(px);
        // Rouverte ailleurs : l'ancienne part APRÈS que la vidéo l'a quittée.
        self.pip = Some(pip);
        self.update(|s| s.pip_active = true);
        true
    }
}

impl Player {
    /// Réduit la lecture dans sa fenêtre PiP (ou change sa taille). `false` : une fenêtre ouverte
    /// a seulement changé de taille (rien de plus à publier).
    pub(crate) fn enter_pip_linux(&mut self, request: PipRequest, labels: &PipLabels, cx: &mut Context<Self>) -> bool {
        let open = self.inner.pip.as_mut();
        if let Some(target) = open.map(|pip| pip.retarget(request.mode, (request.width, request.height))) {
            self.resize_pip_linux(target, cx);
            return false;
        }
        if self.inner.surface.is_some() {
            let title = SharedString::from(labels.title.clone());
            self.open_pip_linux(last_corner(), (request.width, request.height), title, None, cx);
        }
        true
    }

    /// Ouvre la fenêtre PiP au coin `corner`, la vidéo à la taille `video` (bornée par l'écran) ;
    /// une fenêtre PiP déjà ouverte est remplacée.
    pub(crate) fn open_pip_linux(
        &mut self,
        corner: Corner,
        video: (f64, f64),
        title: SharedString,
        poster: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let area = screen(cx);
        let (w, h) = crate::pip::linux_window_size(video, self.inner.picture_aspect(), &area);
        let margin = px(rules::MARGIN as f32);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(w as f32), px(h as f32)),
            ))),
            titlebar: None,
            focus: false,
            kind: WindowKind::LayerShell(LayerShellOptions {
                namespace: "tentacle-pip".into(),
                layer: Layer::Overlay,
                anchor: corner.anchor(),
                margin: Some((margin, margin, margin, margin)),
                // Au clic seulement (Espace : pause) ; jamais pris à l'ouverture.
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                ..LayerShellOptions::default()
            }),
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..WindowOptions::default()
        };
        let snapshot = PipSnapshot::of(self.state());
        let signals = self.pip_tx.clone();
        let opened = cx.open_window(options, move |_, cx| {
            cx.new(|cx| {
                let mut view = PipView::new(snapshot, signals, title, false, cx);
                view.poster = poster;
                view
            })
        });
        let Ok(handle) = opened else { return false };
        let adopted = handle
            .update(cx, |_, window, _| {
                self.inner.adopt_pip_linux(window, corner, (w, h), area)
            })
            .unwrap_or(false);
        if !adopted {
            close_window(handle, cx);
            return false;
        }
        LAST_CORNER.with(|c| c.set(corner));
        if let Some(old) = self.pip_window.replace(handle) {
            close_window(old, cx);
        }
        true
    }

    /// Un glisser lâché : vers un autre coin, la fenêtre y est rouverte.
    pub(crate) fn pip_dragged(&mut self, dx: f64, dy: f64, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let corner = pip.corner().after_drag(dx, dy, pip.size(), &pip.area());
        if corner == pip.corner() {
            return;
        }
        let video = pip.video_size();
        let (title, poster) = self
            .pip_window
            .and_then(|handle| {
                handle
                    .read(cx)
                    .ok()
                    .map(|view| (view.title.clone(), view.poster.clone()))
            })
            .unwrap_or_default();
        self.open_pip_linux(corner, video, title, poster, cx);
    }

    /// La fenêtre PiP prend la taille de `to` (sur place) ; la vidéo prêtée et mpv suivent.
    pub(crate) fn resize_pip_linux(&mut self, to: Box2, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.place(&to);
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |_, window, _| {
                window.resize(size(px(to.width as f32), px(to.height as f32)));
            });
        }
        self.inner.fit_lent();
    }
}

//! Le PiP de Linux (Wayland), côté lecteur. Par défaut il est ANCRÉ dans la fenêtre de
//! l'application (`pip_docked.rs`) ; ce fichier porte ce qui est commun aux deux modes et le mode
//! FLOTTANT (le bouton « détacher ») : la fenêtre naît en SUPERPOSITION dans un coin de
//! l'écran (`pip/linux_window.rs`), la vidéo lui est prêtée ; un glisser franc vers un autre coin
//! la ROUVRE là (la vidéo passe de l'une à l'autre, puis l'ancienne se ferme) ; la taille (molette,
//! bord tiré) change sur place. Le compositeur pose la fenêtre, rien ne la déplace : c'est
//! l'IMAGE qui vole du lecteur à son cadre, et retour (`pip_flight.rs`). Le dernier coin choisi
//! sert au PiP suivant de la session.
//!
//! Changer de taille (flottante), en trois temps : la taille est DEMANDÉE (`resize_pip_linux`) ;
//! quand la fenêtre l'a prise (`pip_configured`), l'image prêtée s'y range, appliquée AVEC le
//! dépôt suivant de la fenêtre (sous-surface synchrone : ni une trame avant, ni une après) ; la
//! main posée (`SETTLE`), la sous-surface redevient libre et mpv rend à la nouvelle taille — une
//! seule chaîne d'images refaite par geste, pas une par point tiré.

use std::cell::Cell;
use std::time::Duration;

use gpui::layer_shell::{KeyboardInteractivity, Layer, LayerShellOptions};
use gpui::{
    AppContext as _, Bounds, Context, SharedString, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, point, px, size,
};

use crate::contract::{PipMode, PipRequest};
use crate::pip::resize::Lead;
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

/// Sans geste depuis ce délai, le changement de taille est posé : mpv rend à la nouvelle taille.
const SETTLE: Duration = Duration::from_millis(60);

/// Le PiP ancré dans la fenêtre de l'application (le défaut).
#[path = "pip_docked.rs"]
mod docked;
/// L'envol de l'image à l'entrée et au retour.
#[path = "pip_flight.rs"]
mod flight;
/// Le glissement de la taille à la molette.
#[path = "pip_glide.rs"]
mod glide;
/// L'écran de la fenêtre PiP : celui de l'application, puis celui qu'elle dit.
#[path = "pip_screen.rs"]
mod screen;
/// L'échange de tampon à l'arrêt, quand mpv a rendu à sa nouvelle taille.
#[path = "pip_swap.rs"]
mod swap;

impl Inner {
    /// Fait de `window` (née en superposition) la fenêtre PiP et lui prête la vidéo — tout de
    /// suite, ou à sa première image si l'image doit y VOLER (`fly` : `pip_flight.rs`). `false` :
    /// la vidéo n'a pas pu passer (elle reste où elle était).
    fn adopt_pip_linux(
        &mut self,
        window: &gpui::Window,
        corner: Corner,
        size: (f64, f64),
        area: Box2,
        fly: bool,
    ) -> bool {
        let Some(anchor) = super::surface::WindowAnchor::of(window) else {
            return false;
        };
        let home = screen::home();
        let pip = PipWindow::adopt(&anchor, corner, size, self.picture_aspect(), area, home.scale);
        if !(fly && self.plan_arrival(&pip, &home)) {
            let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(pip.host())) else {
                return false;
            };
            self.set_output_size(px);
        }
        // Rouverte ailleurs : l'ancienne part APRÈS que la vidéo l'a quittée.
        self.pip = Some(pip);
        self.update(|s| s.pip_active = true);
        true
    }

    /// Le changement de taille est posé : la sous-surface redevient libre, mpv rend à `px`.
    fn settle_lent(&mut self, px: Option<(u32, u32)>) {
        if self.pip.is_none() {
            return; // la vidéo est rentrée entre-temps
        }
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.settle_lent();
        }
        if let Some(px) = px {
            self.set_output_size(px);
        }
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
            let (title, video) = (SharedString::from(labels.title.clone()), (request.width, request.height));
            // Ancrée dans la fenêtre de l'application ; impossible (ou demandée flottante) : la
            // superposition, dans le dernier coin choisi.
            let docked = request.mode == PipMode::Docked && self.open_pip_docked(video, title.clone(), None, cx);
            if !docked {
                self.open_pip_linux(last_corner(), video, title, None, cx);
            }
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
        // Sur l'écran de l'application ; une fenêtre PiP déjà ouverte (un autre coin) garde le sien.
        let (display_id, home) = screen::target(cx);
        let floating = self.inner.pip.as_ref().filter(|pip| !pip.is_docked());
        let area = floating.map(|pip| pip.area()).unwrap_or(home);
        let (w, h) = crate::pip::linux_window_size(video, self.inner.picture_aspect(), &area);
        let margin = px(rules::MARGIN as f32);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(w as f32), px(h as f32)),
            ))),
            titlebar: None,
            focus: false,
            display_id,
            kind: WindowKind::LayerShell(LayerShellOptions {
                namespace: "tentacle-pip".into(),
                layer: Layer::Overlay,
                anchor: corner.anchor(),
                margin: Some((margin, margin, margin, margin)),
                // JAMAIS le clavier (le panneau non activant de macOS). « Au clic » ne suffit pas :
                // KWin donne le clavier à une superposition qui l'accepte dès qu'elle paraît — la
                // fenêtre de l'application devenait inactive, et GPUI bride une fenêtre inactive à
                // 30 images par seconde : toute l'app traînait tant que le PiP était ouvert
                // (mesuré : 33 à 50 ms entre deux images, contre 16,7). Espace reste à
                // l'application (`stage/pip.rs`, `space_in_app`).
                keyboard_interactivity: KeyboardInteractivity::None,
                ..LayerShellOptions::default()
            }),
            // Elle-même n'est donc jamais « active » : sans bridage, ses fondus, son tirage et son
            // mouvement se dessinent à la cadence de l'écran (elle ne dessine que sur demande).
            inactive_frame_interval: None,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..WindowOptions::default()
        };
        let snapshot = PipSnapshot::of(self.state());
        let signals = self.pip_tx.clone();
        // Réduire : l'image vole du lecteur à son cadre (rouverte dans un autre coin : sur place).
        let fly = self.inner.pip.is_none() && Self::flies(cx);
        let opened = cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                let mut view = PipView::new(snapshot, signals, title, false, cx);
                view.poster = poster;
                view.grips = corner.grips();
                view.flying = fly;
                view.watch_size(window, cx);
                view
            })
        });
        let Ok(handle) = opened else { return false };
        let adopted = handle
            .update(cx, |_, window, _| {
                self.inner.adopt_pip_linux(window, corner, (w, h), area, fly)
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
        let flying = |pip: &PipWindow| pip.flight.borrow().is_some();
        if self.inner.pip.as_ref().is_some_and(flying) {
            self.fly_in(cx);
        } else {
            // Pas d'envol : le cadre paraît tout de suite ; la vidéo est posée avec la première
            // image de la fenêtre, puis rendue à elle-même.
            let _ = handle.update(cx, |view, _, _| view.flying = false);
            self.settle_pip_soon(None, cx);
        }
        true
    }

    /// Un glisser lâché : vers un autre coin, la fenêtre y est rouverte.
    pub(crate) fn pip_dragged(&mut self, dx: f64, dy: f64, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref().filter(|pip| !pip.is_docked()) else {
            return;
        };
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

    /// Un cran de molette : la taille visée, sur l'écran où la fenêtre est vraiment.
    pub(crate) fn pip_wheel_target(&mut self, factor: f64, cx: &mut Context<Self>) -> Option<Box2> {
        self.refresh_pip_area(cx);
        let pip = self.inner.pip.as_mut()?;
        let (width, _) = pip.video_size();
        Some(pip.retarget(pip.mode(), (width * factor, 0.0)))
    }

    /// La main tire un bord : elle demande une fenêtre de `width` × `height` points.
    pub(crate) fn pip_pulled(&mut self, lead: Lead, width: f64, height: f64, cx: &mut Context<Self>) {
        self.refresh_pip_area(cx);
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.glide.take(); // la main reprend la taille : un glissement de molette s'arrête
        let to = pip.pulled(lead, (width, height));
        if (to.width, to.height) != pip.size() {
            self.resize_pip_linux(to, cx);
        }
    }

    /// La taille de `to` est DEMANDÉE (sur place) ; l'image suivra la fenêtre quand elle l'aura
    /// prise (`pip_configured`).
    pub(crate) fn resize_pip_linux(&mut self, to: Box2, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.request(&to);
        if pip.is_docked() {
            return self.place_card(to, cx); // dans NOTRE fenêtre : sans attendre le compositeur
        }
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |_, window, _| {
                window.resize(size(px(to.width as f32), px(to.height as f32)));
                // La demande part avec le dépôt suivant de la fenêtre : qu'il y en ait un.
                window.refresh();
            });
        }
    }

    /// La fenêtre a pris cette taille (ou son écran a dit son échelle) : l'image prêtée s'y range,
    /// appliquée avec le dépôt suivant de la fenêtre ; la sortie de mpv suit une fois la main posée.
    pub(crate) fn pip_configured(&mut self, width: f64, height: f64, scale: f64, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        if pip.is_docked() {
            return self.popup_configured(width, height, cx);
        }
        if !pip.configured((width, height), scale) {
            return;
        }
        // En vol : l'image garde sa trajectoire (son cadre et son échelle sont retenus pour l'arrivée).
        if pip.flight.borrow().is_some() || pip.swap.get().is_some() {
            return;
        }
        let px = self.inner.surface.as_deref_mut().and_then(|s| s.fit_lent());
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |_, window, _| window.refresh());
        }
        self.settle_pip_soon(px, cx);
    }

    /// Dans `SETTLE`, sauf nouveau changement (la tâche lâchée s'arrête) : la sous-surface
    /// redevient libre et mpv rend à `px`.
    fn settle_pip_soon(&mut self, px: Option<(u32, u32)>, cx: &mut Context<Self>) {
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = this.update(cx, |player, _| player.inner.settle_lent(px));
        }));
    }
}

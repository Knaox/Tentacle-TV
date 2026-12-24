//! Le PiP de macOS, côté lecteur, ce que la MAIN y fait (04/12/2026, K-8 et K-10) : ancrée, elle
//! PORTE la carte dans la fenêtre de l'application (`pip_carried`), qui garde la carte dans la
//! zone de sa page ; dans les deux modes elle TIRE un bord (`pip_pulled`) — le ratio, les bornes
//! et le coin tenu sont ceux des règles communes (`pip/resize.rs`, `pip/docked.rs`). Lâchée, la
//! place est retenue sur l'appareil (`tentacle_pip_docked_spot`). La vue apprend les bords qui se
//! tirent (`push_pip_grips`) à chaque changement de place, de taille ou de mode.

use futures_channel::mpsc::UnboundedSender;
use gpui::Context;

use crate::contract::PipRequest;
use crate::pip::PipSignal;
use crate::pip::docked;
use crate::pip::resize::Lead;

use super::super::inner::Inner;
use super::super::player::Player;

impl Inner {
    /// Fait de la fenêtre GPUI `window` la fenêtre PiP (`lend_to_pip` lui prêtera la couche vidéo) ; rend la
    /// place visée (la fenêtre est posée sur l'image du lecteur, d'où elle part).
    #[cfg(target_os = "macos")]
    pub(in crate::video) fn adopt_pip(
        &mut self,
        window: &gpui::Window,
        request: PipRequest,
        tx: &UnboundedSender<PipSignal>,
        spot: crate::pip::docked::Spot,
    ) -> Option<crate::pip::rules::Box2> {
        let main_view = self.host.main_view()?;
        let anchor = super::super::surface::WindowAnchor::of(window)?;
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
            spot,
        };
        let moves = tx.clone();
        let on_move = Box::new(move || {
            let _ = moves.unbounded_send(PipSignal::Moved);
        });
        let (pip, target) = crate::pip::PipWindow::adopt(&anchor, &main_view, start, on_resize, on_move)?;
        self.pip = Some(pip);
        self.update(|s| s.pip_active = true);
        Some(target)
    }

    /// La couche vidéo passe à la fenêtre PiP, une fois : quand cette fenêtre est À L'ÉCRAN, posée sur l'image du
    /// lecteur. Prêtée dès sa naissance, la vidéo n'était plus nulle part pendant deux trames, et le lecteur noir.
    /// Vrai : c'est fait.
    pub(in crate::video) fn lend_to_pip(&mut self) -> bool {
        let Some(host) = self.pip.as_ref().filter(|pip| pip.is_up()).map(|pip| pip.host_view()) else {
            return false;
        };
        let host = (host as *const objc2_app_kit::NSView).cast::<std::ffi::c_void>();
        if let Some(px) = self.surface.as_deref_mut().and_then(|s| s.lend(host)) {
            self.set_output_size(px);
        }
        true
    }
}

impl Player {
    /// La main porte la carte ancrée : son coin haut-gauche demandé (repère de l'écran), gardé
    /// dans la zone de la page. Un mouvement en cours (l'entrée, un cran de molette) s'arrête.
    pub(crate) fn pip_carried(&mut self, x: f64, y: f64, _cx: &mut Context<Self>) {
        let Some(to) = self.inner.pip.as_ref().and_then(|pip| pip.carried((x, y))) else {
            return;
        };
        self.pip_motion = None;
        if let Some(pip) = self.inner.pip.as_ref() {
            pip.place(&to);
        }
    }

    /// Un geste est fini (carte lâchée, bord lâché) : ancrée, sa place est retenue sur l'appareil.
    pub(crate) fn pip_dropped(&mut self, cx: &mut Context<Self>) {
        let spot = self.inner.pip.as_ref().and_then(|pip| pip.settle_spot(&pip.current()));
        if let Some(spot) = spot {
            docked::remember(spot, cx);
        }
        self.push_pip_grips(cx);
    }

    /// La main tire un bord : la taille de fenêtre qu'elle demande, `lead` menant.
    pub(crate) fn pip_pulled(&mut self, lead: Lead, width: f64, height: f64, _cx: &mut Context<Self>) {
        let Some(to) = self
            .inner
            .pip
            .as_ref()
            .and_then(|pip| pip.pulled(lead, (width, height)))
        else {
            return;
        };
        self.pip_motion = None;
        if let Some(pip) = self.inner.pip.as_ref() {
            pip.place(&to);
        }
    }

    /// La vue apprend les bords qui se tirent (ceux d'en face du coin tenu).
    pub(crate) fn push_pip_grips(&mut self, cx: &mut Context<Self>) {
        let (Some(grips), Some(handle)) = (self.inner.pip.as_ref().map(|pip| pip.grips()), self.pip_window) else {
            return;
        };
        let _ = handle.update(cx, |view, _, cx| {
            if view.hand.grips != grips {
                view.hand.grips = grips;
                cx.notify();
            }
        });
    }
}

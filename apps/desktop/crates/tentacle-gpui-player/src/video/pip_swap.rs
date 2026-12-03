//! L'ÉCHANGE de tampon du PiP (Linux), l'image à l'arrêt. Le tampon de mpv change de FORME d'une
//! fenêtre à l'autre — dans le lecteur il porte ses bandes noires, dans le PiP l'image seule — et
//! son cadre (`wp_viewport`) doit changer avec lui, DANS LE MÊME DÉPÔT : l'un sans l'autre, l'image
//! est écrasée ou étirée. Un délai fixe ne tient pas : mpv met 40 à 80 ms à rendre à une autre
//! taille dans l'app (3 à 35 ms sur une mire), et la fenêtre PiP dépose pendant ce temps — mesuré
//! sur un film 2,39:1 : l'image écrasée 32 à 67 ms à chaque arrivée, étirée 39 à 52 ms au retour.
//!
//! On attend donc mpv. `osd-dimensions` (observée, `translate.rs`) change quand il a refait sa
//! chaîne d'images — mais il la refait juste APRÈS avoir présenté une image, et ne rend à la
//! nouvelle taille qu'à l'image SUIVANTE du film (42 ms plus tard à 24 i/s : mesuré). Le signal
//! est donc : `osd-dimensions` à la taille attendue, PUIS la position de l'image affichée qui
//! avance (l'horloge du lecteur, lue sans bloquer). Ce n'est pas l'instant EXACT du tampon neuf
//! (mpv annonce une image avant de la déposer : à une douzaine de millisecondes près, mesuré) :
//! il reste, une fois sur six à dix au banc, UNE image où le cadre devance ou suit son tampon —
//! le dater d'après la cadence du film (une période après le signal) a fait pire (essayé le
//! 04/12). Le savoir au juste demande que mpv le dise (son contexte `wlhostvk`).
//! D'ici là l'ancien tampon garde son cadre
//! (l'image reste juste, en lecture) ; à l'image de la fenêtre PiP qui suit, le nouveau cadre est
//! posé — appliqué avec son dépôt, sur le tampon neuf (sous-surface synchrone). En pause, mpv
//! redessine aussitôt : un court délai suffit. Sans signal (`PATIENCE`), on pose quand même.
//! Arrivée : le cadre et les commandes paraissent ensuite. Retour : le lecteur reprend une image
//! déjà à sa forme.

use std::time::{Duration, Instant};

use gpui::{Context, WeakEntity, Window};

use crate::pip::{AfterFlight, Flight, PipView, PipWindow, Swap, same_shape};
use crate::video::mpv::Node;

use super::super::inner::Inner;
use super::super::player::Player;
use super::flight::rect;
use super::screen;

/// Passé ce délai sans que mpv ait dit rendre à sa nouvelle taille, on ne l'attend plus.
const PATIENCE: Duration = Duration::from_millis(350);
/// Après le signal : en pause (mpv redessine aussitôt), ou si l'image n'avance plus, ce délai.
const REDRAW: Duration = Duration::from_millis(12);
const STILL: Duration = Duration::from_millis(120);
/// Le filet : une fenêtre PiP qui ne se dessine plus (aucune image) ne retient pas l'échange.
const GUARD: Duration = Duration::from_millis(700);

/// L'image suivante de la fenêtre PiP regardera si mpv a rendu.
fn next_frame(window: &Window, player: WeakEntity<Player>) {
    window.on_next_frame(move |window, cx| {
        let _ = player.update(cx, |player, cx| player.swap_frame(window, cx));
    });
}

impl Inner {
    /// mpv dit la taille à laquelle il REND (`osd-dimensions`) : l'échange en attente la guette —
    /// à la taille attendue, il retient l'image affichée à cet instant.
    pub(crate) fn output_resized(&mut self, value: &Node) {
        let Some(width) = value.f64("w").map(|w| w.round() as u32) else {
            return;
        };
        let shown = self.shown_position();
        if let Some(pip) = self.pip.as_ref() {
            pip.output.set(Some(width));
            if let Some(mut swap) = pip.swap.get().filter(|swap| swap.signalled.is_none())
                && width.abs_diff(swap.awaited) <= 1
            {
                swap.signalled = Some((shown, Instant::now()));
                pip.swap.set(Some(swap));
            }
        }
        // Bancs : l'instant du signal, dans le fil de la trace Wayland (`TENTACLE_PIP_TRACE`).
        #[cfg(feature = "bench")]
        if std::env::var_os("TENTACLE_PIP_TRACE").is_some() {
            eprintln!("[pip] mpv rend à {width} px de large (image {shown:.3})");
        }
    }

    /// La position de l'image AFFICHÉE (l'horloge du lecteur : lue sans bloquer mpv).
    fn shown_position(&self) -> f64 {
        let clock = self.core.as_ref().and_then(|core| core.clock().position(false));
        clock.map_or(f64::NAN, |sample| sample.position)
    }

    /// mpv rend-il à la taille de `swap` — son tampon neuf est-il déposé ?
    fn swapped(&self, swap: &Swap) -> bool {
        let Some((at_signal, since)) = swap.signalled else {
            return false;
        };
        let moved = self.shown_position().to_bits() != at_signal.to_bits();
        let wait = if self.shadow.paused { REDRAW } else { STILL };
        moved || since.elapsed() >= wait
    }
}

impl Player {
    /// L'image est arrivée dans son cadre. Son tampon portait des bandes (`swap`) : mpv rend à la
    /// taille du cadre, et le cadre sans bandes attend ce tampon-là ; sinon tout de suite.
    pub(in crate::video) fn land(&mut self, swap: bool, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let (_, px) = pip.picture();
        if !swap {
            if let Some(px) = self.inner.surface.as_deref_mut().and_then(|s| s.fit_lent()) {
                self.inner.set_output_size(px);
            }
            return self.show_landed(cx);
        }
        pip.swap.set(Some(Swap::new(px.0, AfterFlight::Land, None)));
        self.inner.set_output_size(px);
        self.start_swap(cx);
    }

    /// Le cadre et les commandes paraissent autour de l'image posée ; ce dépôt applique sa place.
    fn show_landed(&mut self, cx: &mut Context<Self>) {
        let landed = |pip: &PipWindow| pip.flight.borrow().is_none();
        if !self.inner.pip.as_ref().is_some_and(landed) {
            return; // fermée, ou déjà repartie vers le lecteur
        }
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |view, window, cx| {
                view.flying = false;
                cx.notify();
                window.refresh();
            });
        }
        self.refresh_pip_host(cx);
        self.settle_pip_soon(None, cx);
    }

    /// L'image est arrivée à la place du lecteur : il la reprend. Si son tampon doit y porter des
    /// bandes noires, mpv rend d'abord à la taille du lecteur, ICI — le lecteur reçoit une image
    /// déjà à sa forme.
    pub(in crate::video) fn hand_back(&mut self, flight: Flight, cx: &mut Context<Self>) {
        let (home, aspect, far) = (screen::home(), self.inner.picture_aspect(), flight.destination());
        let buffer = home.buffer_aspect(aspect);
        let (Some(px), false) = (home.pixels(), same_shape(aspect, buffer)) else {
            return self.exit_pip(true, cx);
        };
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let shown = Flight::new(far, far, 0.0, AfterFlight::Restore)
            .with_buffer(aspect, buffer)
            .shown(&far);
        pip.swap.set(Some(Swap::new(px.0, AfterFlight::Restore, Some(shown))));
        self.inner.set_output_size(px);
        self.start_swap(cx);
    }

    /// L'échange est demandé : chaque image de la fenêtre PiP regarde si mpv a rendu.
    fn start_swap(&mut self, cx: &mut Context<Self>) {
        self.host_frame(cx, Self::swap_frame);
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(GUARD).await;
            let _ = this.update(cx, |player, cx| player.conclude_swap(cx));
        }));
    }

    /// Une image de la fenêtre PiP pendant l'échange.
    fn swap_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let Some(swap) = pip.swap.get() else { return };
        if swap.applied {
            // Le cadre du lecteur est à l'écran depuis l'image d'avant : il reprend l'image.
            let me = cx.weak_entity();
            return cx.defer(move |cx| {
                let _ = me.update(cx, |player, cx| player.exit_pip(true, cx));
            });
        }
        // La fenêtre dépose à chaque image : celles de mpv continuent de passer d'ici là.
        window.refresh();
        let rendered = self.inner.swapped(&swap);
        #[cfg(feature = "bench")]
        if std::env::var_os("TENTACLE_PIP_TRACE").is_some() {
            eprintln!(
                "[pip] échange : image {:.3}, rendu {rendered}",
                self.inner.shown_position()
            );
        }
        if !rendered && swap.since.elapsed() < PATIENCE {
            // La fenêtre hôte va se dessiner — ancrée, c'est la page de l'application : plusieurs
            // millisecondes. Si mpv dépose son tampon neuf pendant ce temps, le dépôt de la
            // fenêtre l'emporte dans l'ancien cadre (mesuré dans l'app : une image fausse, une
            // fois sur deux). On regarde donc de nouveau juste APRÈS ce dépôt.
            cx.spawn(async move |this, cx| {
                let _ = this.update(cx, |player, cx| player.swap_late(cx));
            })
            .detach();
            return next_frame(window, cx.weak_entity());
        }
        self.finish_swap(swap, Some(&mut *window), cx);
        if swap.after == AfterFlight::Restore {
            next_frame(window, cx.weak_entity());
        }
    }

    /// La fenêtre hôte vient de déposer son image, et mpv a rendu entre-temps : le cadre est posé
    /// TOUT DE SUITE, par un dépôt à nous de cette fenêtre (`commit_host`) — avant l'image suivante
    /// de l'écran, au lieu d'une image entière plus tard.
    fn swap_late(&mut self, cx: &mut Context<Self>) {
        let waiting = |pip: &PipWindow| pip.swap.get().filter(|swap| !swap.applied);
        let Some(swap) = self.inner.pip.as_ref().and_then(waiting) else {
            return;
        };
        if self.inner.swapped(&swap) {
            self.finish_swap(swap, None, cx);
            if let Some(surface) = self.inner.surface.as_deref_mut() {
                surface.commit_host();
            }
        }
    }

    /// mpv a rendu (ou on ne l'attend plus) : le cadre de son tampon neuf est posé — il s'applique
    /// avec le dépôt suivant de la fenêtre hôte. `window` : cette fenêtre, depuis une de ses images.
    fn finish_swap(&mut self, mut swap: Swap, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        match swap.after {
            // Le cadre sans bandes, sur le tampon neuf ; la carte et ses commandes paraissent.
            AfterFlight::Land => {
                pip.swap.set(None);
                let _ = self.inner.surface.as_deref_mut().and_then(|s| s.fit_lent());
                let land = |view: &mut PipView, cx: &mut Context<PipView>| {
                    view.flying = false;
                    cx.notify();
                };
                match (window, self.pip_window) {
                    (Some(window), _) => self.with_pip_view(window, cx, land),
                    (None, Some(handle)) => drop(handle.update(cx, |view, _, cx| land(view, cx))),
                    _ => {}
                }
                self.settle_pip_soon(None, cx);
            }
            // Le cadre à bandes ; l'image d'après (déjà armée), le lecteur reprend.
            AfterFlight::Restore => {
                swap.applied = true;
                pip.swap.set(Some(swap));
                if let (Some(shown), Some(surface)) = (swap.shown, self.inner.surface.as_deref_mut()) {
                    surface.fly_lent(rect(&shown));
                }
            }
        }
    }

    /// Linux : de retour au lecteur, la vidéo est tenue par-dessus la page jusqu'à ce que celle du
    /// lecteur se redessine (`slot_seen`) ; si elle ne revient pas (une autre page est restée), la
    /// vidéo redescend d'elle-même.
    pub(in crate::video) fn lower_soon(&mut self, cx: &mut Context<Self>) {
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            let patience = std::time::Duration::from_millis(600);
            cx.background_executor().timer(patience).await;
            let _ = this.update(cx, |player, _| {
                let free = player.inner.pip.is_none();
                if let Some(surface) = player.inner.surface.as_deref_mut().filter(|_| free) {
                    surface.hold(super::super::surface::Hold::Release);
                }
            });
        }));
    }

    /// Le filet : l'échange n'a pas abouti (la fenêtre PiP ne se dessine plus) — on conclut.
    fn conclude_swap(&mut self, cx: &mut Context<Self>) {
        let Some(swap) = self.inner.pip.as_ref().and_then(|pip| pip.swap.take()) else {
            return;
        };
        match swap.after {
            AfterFlight::Restore => self.exit_pip(true, cx),
            AfterFlight::Land => self.land(false, cx),
        }
    }
}

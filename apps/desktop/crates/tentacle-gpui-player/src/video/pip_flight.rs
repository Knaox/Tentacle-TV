//! L'ENVOL de l'image, côté lecteur (Linux) : réduire, l'image part du lecteur et rejoint son
//! cadre dans la fenêtre PiP (280 ms) ; « revenir au lecteur », elle y retourne (220 ms), puis le
//! lecteur la reprend — le geste de macOS et de Windows, où c'est la fenêtre qui se déplace
//! (`pip_motion.rs`). Ici c'est la sous-surface vidéo qui vole : ANCRÉE, dans la fenêtre de
//! l'application, dont elle reste l'enfant ; flottante, enfant de la fenêtre PiP (une
//! superposition, qui ne bouge pas), dont elle peut déborder. Règles : `pip/flight.rs`
//! (d'où elle part, selon ce qu'on sait de la fenêtre de l'application), `pip/linux_flight.rs`
//! (l'horloge, le tampon et ses bandes noires).
//!
//! Une image de l'envol par image de la fenêtre HÔTE (`on_next_frame` : la cadence de l'ÉCRAN, pas
//! un minuteur à 60 Hz), posée AVEC le dépôt de cette fenêtre (sous-surface synchrone). La
//! passation est sans clignement : à l'entrée, l'image reste dans le lecteur, PAR-DESSUS la page
//! qui revient, jusqu'à la première image de la fenêtre PiP — elle y passe alors, là où elle
//! était ; au retour, elle revient sous la fenêtre de l'application par-dessus la page, jusqu'à ce
//! que le lecteur se redessine. mpv ne change de taille qu'à l'ARRÊT (`pip_swap.rs`) — sauf quand
//! ses deux tampons ont la même forme. Mouvement réduit (réglage du système) : aucun envol.

use std::time::{Duration, Instant};

use gpui::{Context, WeakEntity, Window};

use crate::pip::flight::Home;
use crate::pip::geometry::{GROW_MS, SHRINK_MS};
use crate::pip::{AfterFlight, Flight, PipWindow};

use super::super::inner::Inner;
use super::super::player::Player;
use super::super::surface::{Hold, RectPt};
use super::screen;

/// Une fenêtre PiP qui ne se dessinerait pas (écran éteint) ne garde pas l'image en otage :
/// passé ce délai après la fin prévue, l'envol est conclu d'office.
const PATIENCE: Duration = Duration::from_millis(600);
/// Le système (ou l'application) demande moins de mouvement.
fn motion_reduced(cx: &gpui::App) -> bool {
    tentacle_gpui_kit::device::reduced_motion() || cx.reduce_motion()
}

/// La durée d'un envol. Bancs (`bench`) : `TENTACLE_PIP_FLIGHT_MS` l'étire, pour le photographier.
fn duration(ms: f64) -> f64 {
    #[cfg(feature = "bench")]
    if let Some(slow) = std::env::var("TENTACLE_PIP_FLIGHT_MS")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        return slow;
    }
    ms
}

fn ratio(width: f64, height: f64, fallback: f64) -> f64 {
    if width >= 1.0 && height >= 1.0 {
        width / height
    } else {
        fallback
    }
}

pub(super) fn rect(b: &crate::pip::rules::Box2) -> RectPt {
    RectPt {
        x: b.x,
        y: b.y,
        width: b.width,
        height: b.height,
    }
}

/// L'image suivante de la fenêtre PiP fera avancer l'envol.
fn next_frame(window: &Window, player: WeakEntity<Player>) {
    window.on_next_frame(move |window, cx| {
        let _ = player.update(cx, |player, cx| player.fly_frame(window, cx));
    });
}

impl Inner {
    /// Prépare l'ARRIVÉE de l'image dans `pip` (pas encore adoptée) : elle reste visible dans le
    /// lecteur, par-dessus la page, jusqu'à la première image de la fenêtre PiP. `false` : pas
    /// d'envol (rien à montrer).
    pub(in crate::video) fn plan_arrival(&mut self, pip: &PipWindow, home: &Home) -> bool {
        let aspect = self.picture_aspect();
        let Some(surface) = self.surface.as_deref_mut() else {
            return false;
        };
        let ((slot, _), buffer) = (pip.picture(), surface.pixel_size());
        let far = pip.far_end(home, aspect);
        // Le tampon du lecteur vole tel quel, bandes noires comprises.
        let flight = Flight::new(far, slot, duration(SHRINK_MS), AfterFlight::Land)
            .with_buffer(aspect, ratio(f64::from(buffer.0), f64::from(buffer.1), aspect));
        *pip.flight.borrow_mut() = Some(flight);
        surface.hold(Hold::Leaving);
        true
    }
}

impl Player {
    /// L'envol est-il permis ? (jamais avec le mouvement réduit).
    pub(in crate::video) fn flies(cx: &gpui::App) -> bool {
        !motion_reduced(cx)
    }

    /// L'arrivée est préparée : elle part à la première image de la fenêtre hôte (la fenêtre
    /// PiP, flottante ; celle de l'application, ancrée — `pip_docked.rs`).
    pub(in crate::video) fn fly_in(&mut self, cx: &mut Context<Self>) {
        self.host_frame(cx, Self::fly_frame);
        self.watch_flight(duration(SHRINK_MS), cx);
    }

    /// « Revenir au lecteur » : l'image s'envole vers le lecteur, qui la reprend à l'arrivée.
    /// `false` : pas d'envol (mouvement réduit, pas de fenêtre) — à l'appelant de rendre l'image.
    pub(crate) fn fly_back(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(handle) = self.pip_window.filter(|_| !motion_reduced(cx)) else {
            return false;
        };
        let (aspect, home) = (self.inner.picture_aspect(), screen::home());
        let Some(pip) = self.inner.pip.as_ref() else {
            return false;
        };
        // Un envol déjà en cours (l'arrivée) tient sa chaîne d'images : elle mènera aussi celui-ci.
        let chained = match *pip.flight.borrow() {
            Some(flight) if flight.after == AfterFlight::Restore => return true, // déjà en route
            flying => flying.is_some(),
        };
        pip.swap.set(None); // un échange d'arrivée encore en attente est abandonné
        let (slot, _) = pip.picture();
        let far = pip.far_end(&home, aspect);
        // Le tampon du PiP (l'image seule) vole tel quel.
        *pip.flight.borrow_mut() = Some(Flight::new(slot, far, duration(GROW_MS), AfterFlight::Restore));
        // Le lecteur montrera l'image sans bandes (même forme) : mpv rend dès maintenant à SA
        // taille — l'image grandit nette, et le lecteur la reprendra sans rien changer.
        if let Some(px) = home
            .pixels()
            .filter(|_| crate::pip::same_shape(aspect, home.buffer_aspect(aspect)))
        {
            self.inner.set_output_size(px);
        }
        let flying = handle.update(cx, |view, _, cx| {
            view.flying = true;
            cx.notify();
        });
        if !chained {
            self.host_frame(cx, Self::fly_frame);
        }
        self.watch_flight(duration(GROW_MS), cx);
        flying.is_ok()
    }

    /// Une image de la fenêtre PiP : l'envol avance d'autant.
    pub(in crate::video) fn fly_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let Some(mut flight) = *pip.flight.borrow() else { return };
        if !flight.started() && flight.after == AfterFlight::Land {
            // La première image de la fenêtre PiP : la vidéo y passe (elle quitte le lecteur, où
            // elle était restée par-dessus la page). mpv ne change pas encore de taille.
            let host = pip.host();
            if self.inner.surface.as_deref_mut().and_then(|s| s.lend(host)).is_none() {
                pip.flight.borrow_mut().take();
                return;
            }
        }
        let (shown, arrived) = flight.step(now);
        // L'image regagne le lecteur : la page s'enfonce dans son noir en même temps qu'elle grandit (`stage/pip/cover`).
        self.pip_growth = if flight.after == AfterFlight::Restore {
            flight.along()
        } else {
            0.0
        };
        if let Some(surface) = self.inner.surface.as_deref_mut() {
            surface.fly_lent(rect(&shown));
        }
        // La place s'applique avec le dépôt de la fenêtre : qu'elle en fasse un à cette image.
        window.refresh();
        *pip.flight.borrow_mut() = (!arrived).then_some(flight);
        if !arrived {
            return next_frame(window, cx.weak_entity());
        }
        // La suite au tour d'après : cette image d'abord DESSINÉE et déposée (l'échange met le
        // cadre suivant en attente — il ne doit pas partir avec ce dépôt-ci).
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |player, cx| match flight.after {
                AfterFlight::Land => player.land(flight.has_bars(), cx),
                AfterFlight::Restore => player.hand_back(flight, cx),
            });
        })
        .detach();
    }

    /// Le filet : `ms` plus `PATIENCE` après le départ prévu, un envol encore en cours (aucune
    /// image de la fenêtre PiP) est conclu d'office. Remplacé par la pose de l'arrivée, lâché par
    /// la fermeture du PiP.
    fn watch_flight(&mut self, ms: f64, cx: &mut Context<Self>) {
        let wait = Duration::from_secs_f64(ms / 1000.0) + PATIENCE;
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |player, cx| player.conclude_flight(cx));
        }));
    }

    fn conclude_flight(&mut self, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let Some(flight) = pip.flight.borrow_mut().take() else {
            return;
        };
        if flight.after == AfterFlight::Restore {
            return self.exit_pip(true, cx);
        }
        if !flight.started() {
            let host = pip.host();
            let _ = self.inner.surface.as_deref_mut().and_then(|s| s.lend(host));
        }
        self.land(false, cx);
    }
}

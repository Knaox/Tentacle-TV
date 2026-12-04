//! Un cran de molette sous Linux : la taille de la fenêtre PiP GLISSE vers sa cible (120 ms,
//! ease-out cubique — `pip_motion.rs` le fait sur macOS et Windows), une taille par image de la
//! fenêtre (`on_next_frame` : la cadence de l'écran). Plusieurs crans s'enchaînent : chacun part
//! de la cible du précédent (`PipWindow::size`), le glissement repart de la taille du moment. Un
//! bord tiré l'interrompt. Mouvement réduit : la taille, d'un coup.

use std::time::Instant;

use gpui::{Context, WeakEntity, Window, px, size};

use crate::pip::geometry::RESIZE_MS;
use crate::pip::rules::Box2;
use crate::pip::{AfterFlight, Flight, docked};

use super::super::player::Player;

/// L'image suivante de la fenêtre PiP fera avancer le glissement.
fn next_frame(window: &Window, player: WeakEntity<Player>) {
    window.on_next_frame(move |window, cx| {
        let _ = player.update(cx, |player, cx| player.glide_frame(window, cx));
    });
}

impl Player {
    /// La fenêtre PiP glisse vers la taille de `to`.
    pub(crate) fn glide_pip_linux(&mut self, to: Box2, cx: &mut Context<Self>) {
        if self.pip_window.is_none() || !Self::flies(cx) {
            return self.resize_pip_linux(to, cx);
        }
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let (x, y, width, height) = pip.frame();
        // Ancrée : la carte glisse de là où elle est (son coin tenu ne bouge pas) ; flottante : la
        // taille seule (le compositeur tient son coin).
        let from = match pip.is_docked() {
            true => Box2 { x, y, width, height },
            false => Box2 { width, height, ..to },
        };
        // Un glissement en cours tient sa chaîne d'images : elle mènera aussi celui-ci.
        let chained = pip
            .glide
            .replace(Some(Flight::new(from, to, RESIZE_MS, AfterFlight::Land)))
            .is_some();
        pip.request(&to);
        if pip.is_docked() {
            docked::remember(pip.spot_at(&to), cx); // la place de la taille choisie
        }
        if !chained {
            self.host_frame(cx, Self::glide_frame);
        }
    }

    /// Une image de la fenêtre PiP : sa taille avance d'autant (l'image la suit, `pip_configured`).
    fn glide_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let Some(mut glide) = *pip.glide.borrow() else { return };
        let (at, arrived) = glide.step(Instant::now());
        *pip.glide.borrow_mut() = (!arrived).then_some(glide);
        if pip.is_docked() {
            let at = Box2 {
                x: at.x.round(),
                y: at.y.round(),
                width: at.width.round(),
                height: at.height.round(),
            };
            self.place_card(at, cx);
        } else {
            window.resize(size(px(at.width.round() as f32), px(at.height.round() as f32)));
        }
        // La demande part avec le dépôt suivant de la fenêtre : qu'il y en ait un.
        window.refresh();
        if !arrived {
            next_frame(window, cx.weak_entity());
        }
    }
}

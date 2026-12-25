//! LA VIDÉO S'EN VA APRÈS SON IMAGE. Quitter le film, c'est peindre dans la page, à la même place, l'image où il
//! s'arrête (`stage/passage.rs`) ; mais une image de GPUI n'arrive à l'écran qu'une à trois trames après avoir été
//! dessinée, alors qu'une surface retirée l'est aussitôt : on voyait une image NOIRE entre les deux (24/12). Le cœur et la
//! surface restent donc un instant de plus, en pause, SOUS la page, qui les couvre d'elle-même. Ensemble : sous Wayland la
//! surface part avec le cœur, et en HDR rien de ce qui est montré ne change jusque-là.
use std::time::Duration;

use gpui::Context;

use crate::contract::PlayerState;

use super::mpv::MpvCore;
use super::player::Player;
use super::surface::VideoSurface;

/// Le temps laissé, en `TURNS` allers et retours par le fil de l'interface : si la page d'arrivée l'occupe en se
/// construisant, le compte ne reprend qu'une fois cette image partie.
pub(super) const TURN: Duration = Duration::from_millis(50);
pub(super) const TURNS: u32 = 3;

/// Ce qui joue, sorti du lecteur.
pub(super) struct Parting {
    pub core: Option<MpvCore>,
    pub surface: Option<Box<dyn VideoSurface>>,
}

impl Drop for Parting {
    fn drop(&mut self) {
        self.leave_core();
    }
}

impl Parting {
    /// La surface rend d'abord ce qu'elle a créé dans le cœur (`render.h` : le rendu de mpv libéré APRÈS le cœur,
    /// comportement indéfini — Mac Intel), puis le cœur est détruit.
    pub(super) fn leave_core(&mut self) {
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.release_core();
            if let (Some(core), Some(keep)) = (self.core.as_mut(), surface.outlive_core()) {
                core.keep_until_destroyed(keep);
            }
        }
        self.core = None;
    }

    /// Se tait et s'arrête tout de suite ; ne part qu'une fois la page posée dessus.
    pub(super) fn linger(self, cx: &mut Context<Player>) {
        if let Some(core) = &self.core {
            core.set("pause", "yes");
        }
        cx.spawn(async move |_, cx| {
            for _ in 0..TURNS {
                cx.background_executor().timer(TURN).await;
            }
            // Le film qui se replie n'est pas arrêté en route par son propre départ.
            super::driver_lock::before_parting(cx).await;
            drop(self);
        })
        .detach();
    }
}

impl Player {
    /// Une page prend la place du film : à l'arrêt, la vidéo attend dessous que cette page soit à l'écran (`parting`).
    pub(crate) fn part_under_the_page(&mut self) {
        self.parts_late = true;
    }

    /// Arrête et REND tout : le cœur de mpv (détruit hors du fil de l'interface, son cache rendu
    /// au système) et la couche.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        // La fenêtre PiP part avec la lecture (sa fenêtre GPUI comprise).
        let reduced = self.inner.pip.is_some() && super::options::nvidia_driver();
        self.exit_pip(false, cx);
        let me = &mut self.inner;
        me.generation += 1; // les évènements du cœur qui s'en va s'écartent
        me.slot.detach();
        let parting = me.part();
        // Sa fenêtre se ferme d'abord : le pilote de NVIDIA ne rend pas deux surfaces à la fois (`lull.rs`).
        if std::mem::take(&mut self.parts_late) || reduced {
            parting.linger(cx);
        } else {
            drop(parting);
        }
        let me = &mut self.inner;
        me.request = None;
        me.update(|s| {
            *s = PlayerState {
                load_id: s.load_id,
                ..Default::default()
            }
        });
        self.publish(cx);
    }
}

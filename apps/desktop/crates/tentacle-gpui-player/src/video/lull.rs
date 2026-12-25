//! ENTRE DEUX IMAGES DU FILM (Linux, NVIDIA — 25/12).
//!
//! Ouvrir l'incrustation crée une fenêtre, donc une surface Vulkan, sur l'affichage Wayland où mpv présente aussi : le
//! pilote propriétaire de NVIDIA n'y tient pas toujours. Deux vidages : le fil vidéo de mpv tombe en déposant son image,
//! seul dans le pilote, quand le fil de l'interface vient de créer cette surface. Rare — une à trois ouvertures sur cent.
//!
//! mpv ne touche au pilote que deux fois par image : quand il la dessine, dès qu'il l'annonce, et quand il la montre, à
//! la fin de son temps. Entre les deux il dort : la fenêtre naît et meurt dans ce creux. Le son ne s'interrompt pas, rien
//! n'est gardé en mémoire. L'attente vaut une image au plus.
use std::time::{Duration, Instant};

use gpui::{AsyncApp, Context, WeakEntity, WindowHandle};

use crate::pip::PipView;

use super::inner::Inner;
use super::player::Player;

/// Annoncée, une image se dessine en ce temps, largement.
const DRAWN: Duration = Duration::from_millis(6);
/// Une image à 24 par seconde dure 42 ms. Aucune en ce temps : rien ne joue, rien ne se dessine.
const PATIENCE: Duration = Duration::from_millis(60);

/// Le guet du creux, d'après la position de l'image annoncée.
struct Lull {
    known: u64,
    since: Instant,
    announced: Option<Instant>,
}

impl Lull {
    fn new(position: f64, now: Instant) -> Self {
        Self {
            known: position.to_bits(),
            since: now,
            announced: None,
        }
    }

    /// Y est-on ? PUR.
    fn reached(&mut self, position: f64, now: Instant) -> bool {
        if self.announced.is_none() && position.to_bits() != self.known {
            self.announced = Some(now);
        }
        match self.announced {
            Some(at) => now.saturating_duration_since(at) >= DRAWN,
            None => now.saturating_duration_since(self.since) >= PATIENCE,
        }
    }
}

impl Inner {
    /// La position de l'image annoncée, lue sans bloquer mpv ; `None` : pas de film ici, ou il est en pause.
    fn announced(&self) -> Option<f64> {
        let core = self.core.as_ref().filter(|_| !self.shadow.paused)?;
        Some(core.clock().position(false)?.position)
    }

    /// Attend le creux, une image au plus : la fenêtre va naître. Le geste est donné, rien ne bouge encore.
    pub(in crate::video) fn wait_for_lull(&self) {
        let Some(position) = self.announced().filter(|_| super::options::nvidia_driver()) else {
            return;
        };
        let mut lull = Lull::new(position, Instant::now());
        while !lull.reached(self.announced().unwrap_or(position), Instant::now()) {
            std::thread::sleep(Duration::from_micros(500));
        }
    }
}

/// Ferme la fenêtre de l'incrustation dans le creux, sans rien retenir : son cadre s'efface en l'attendant.
pub(super) fn close_window(handle: WindowHandle<PipView>, cx: &mut Context<Player>) {
    cx.spawn(async move |player, cx| {
        if super::options::nvidia_driver() {
            let _ = handle.update(cx, |view, _, cx| {
                view.flying = true;
                cx.notify();
            });
            until_lull(&player, cx).await;
        }
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    })
    .detach();
}

async fn until_lull(player: &WeakEntity<Player>, cx: &mut AsyncApp) {
    let read = |cx: &mut AsyncApp| {
        player
            .read_with(cx, |player, _| player.inner.announced())
            .ok()
            .flatten()
    };
    let Some(position) = read(cx) else {
        // Le film s'en va, mis en pause à l'instant (`parting`), ou l'était : sa dernière image finit de se montrer.
        return cx.background_executor().timer(PATIENCE).await;
    };
    let mut lull = Lull::new(position, Instant::now());
    loop {
        let now = read(cx).unwrap_or(position);
        if lull.reached(now, Instant::now()) {
            return;
        }
        cx.background_executor().timer(Duration::from_millis(1)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_born_once_the_next_picture_is_drawn() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let mut lull = Lull::new(10.0, t0);
        assert!(!lull.reached(10.0, at(30)), "l'image d'avant va se montrer");
        assert!(!lull.reached(10.042, at(31)), "la suivante se dessine");
        assert!(!lull.reached(10.042, at(36)));
        assert!(lull.reached(10.042, at(37)));
    }

    #[test]
    fn a_film_that_shows_nothing_holds_nothing() {
        let t0 = Instant::now();
        let mut lull = Lull::new(10.0, t0);
        assert!(!lull.reached(10.0, t0 + PATIENCE / 2));
        assert!(lull.reached(10.0, t0 + PATIENCE));
        // L'attente entière ne dépasse pas une image et son dessin.
        assert!(PATIENCE + DRAWN < Duration::from_millis(70));
    }
}

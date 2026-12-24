//! Le MOUVEMENT de la fenêtre PiP (`pip/rules/pip_motion` de la coquille CEF) : réduire, l'image
//! part de là où le lecteur la montrait et rejoint son coin (280 ms) ; revenir, l'inverse (220 ms),
//! puis le lecteur la reprend ; un cran de molette, la taille glisse (120 ms). Ease-out cubique ;
//! une image tous les 16 ms ; un pas n'avance jamais de plus de deux images (après un trou du fil
//! principal, l'animation REPREND où elle en était au lieu de sauter). Un mouvement nouveau
//! remplace celui en cours (la tâche lâchée s'arrête).
// Linux : sa fenêtre (une superposition) ne se déplace pas — c'est l'image qui vole
// (`pip_flight.rs`), et sa taille qui glisse (`pip_glide.rs`). Windows : la fenêtre se pose d'un
// coup, l'image vole, animée par le compositeur (`pip_win_flight.rs`). Le pas à pas : macOS seul.
#![cfg_attr(not(target_os = "macos"), allow(unused_imports, dead_code))]

use std::time::{Duration, Instant};

use gpui::Context;

use crate::pip::geometry::{GROW_MS, MAX_STEP_MS, ease_out_cubic, interpolate};
use crate::pip::rules::Box2;

use super::parting::{TURN, TURNS};
use super::player::Player;
use crate::contract::PlayerNotice;

/// Une image à 60 Hz.
const FRAME: Duration = Duration::from_millis(16);
/// Les millisecondes, au plus, où l'on guette la fenêtre qui naît.
const SOON: u32 = 24;

/// Ce qui suit la fin d'un mouvement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AfterMotion {
    Nothing,
    /// Le retour au lecteur : la couche revient à la fenêtre principale.
    Restore,
}

impl Player {
    /// Anime la fenêtre PiP de sa place actuelle à `to`, en `ms` millisecondes.
    pub(crate) fn animate_pip(&mut self, to: Box2, ms: f64, after: AfterMotion, cx: &mut Context<Self>) {
        // Windows : l'envol de l'image ; sans lui (mouvement réduit), posée d'un coup.
        #[cfg(windows)]
        if !self.fly_pip(to, ms, after, cx) {
            self.place_pip_now(to, after, cx);
        }
        #[cfg(target_os = "macos")]
        {
            let Some(from) = self.inner.pip.as_ref().map(|pip| pip.current()) else {
                return;
            };
            super::pip_trace::mark("motion", || format!("{ms} {from:?} -> {to:?}"));
            if let Some(pip) = self.inner.pip.as_ref().filter(|_| after == AfterMotion::Restore) {
                pip.yields();
            }
            self.pip_motion = Some(cx.spawn(async move |this, cx| {
                // La fenêtre naît : la vidéo y passe dès qu'elle est à l'écran, avant que la page ne couvre le lecteur.
                for _ in 0..SOON {
                    let lent = this.update(cx, |player, _| player.inner.lend_to_pip());
                    if lent.unwrap_or(true) {
                        break;
                    }
                    cx.background_executor().timer(Duration::from_millis(1)).await;
                }
                let (mut elapsed, mut last) = (0.0_f64, Instant::now());
                loop {
                    cx.background_executor().timer(FRAME).await;
                    let now = Instant::now();
                    elapsed += (now.duration_since(last).as_secs_f64() * 1000.0).min(MAX_STEP_MS);
                    last = now;
                    let t = if ms > 0.0 { (elapsed / ms).min(1.0) } else { 1.0 };
                    let step = this.update(cx, |player, cx| {
                        player.inner.lend_to_pip();
                        let along = ease_out_cubic(t);
                        if let Some(pip) = player.inner.pip.as_ref() {
                            pip.place(&interpolate(&from, &to, along));
                        }
                        if after == AfterMotion::Restore {
                            player.pip_grows(along as f32, cx);
                        }
                        player.inner.pip.is_some()
                    });
                    match step {
                        Ok(true) if t < 1.0 => continue,
                        Ok(true) => break,
                        _ => return,
                    }
                }
                super::pip_trace::mark("motion-end", String::new);
                if after == AfterMotion::Restore {
                    // La page du lecteur s'ouvre dessous ; l'image ne lui est rendue qu'une fois cette page à l'écran :
                    // une fenêtre retirée l'est aussitôt, une image de GPUI arrive une à trois trames plus tard, et l'on
                    // revoyait la page d'avant entre les deux.
                    let _ = this.update(cx, |player, cx| {
                        player.inner.notice(PlayerNotice::PipGrown);
                        player.publish(cx);
                    });
                    for _ in 0..TURNS {
                        cx.background_executor().timer(TURN).await;
                    }
                    let _ = this.update(cx, |player, cx| player.exit_pip(true, cx));
                }
            }));
        }
        // Linux : une fenêtre en superposition ne se déplace pas — ici la taille, d'un coup
        // (la molette la fait glisser : `pip_glide.rs`).
        #[cfg(target_os = "linux")]
        {
            let _ = ms;
            self.resize_pip_linux(to, cx);
            if after == AfterMotion::Restore {
                self.exit_pip(true, cx);
            }
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        {
            let _ = (to, ms);
            if after == AfterMotion::Restore {
                self.exit_pip(true, cx);
            }
        }
    }

    /// Où en est l'image qui regagne le lecteur (0 → 1) : son cadre et ses commandes s'effacent, et la page derrière elle
    /// s'enfonce dans le noir du lecteur — à l'arrivée, plus rien n'a à changer d'un coup.
    #[cfg(target_os = "macos")]
    fn pip_grows(&mut self, along: f32, cx: &mut Context<Self>) {
        self.pip_growth = along;
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |view, _, cx| {
                view.growth = along;
                cx.notify();
            });
        }
    }

    /// La fenêtre PiP a changé de taille (une image d'animation, la main, l'ancrage) : la sortie de
    /// mpv la suit, et GPUI relit ses bornes. Filet du défaut E-1 : un rappel d'AppKit perdu dans
    /// une mise à jour (« RefCell already borrowed ») ne laisse jamais la mise en page de la fenêtre
    /// à l'ancienne taille — ce rappel-ci arrive par le canal, hors de la mise à jour qui l'a causé.
    pub(crate) fn pip_resized(&mut self, cx: &mut Context<Self>) {
        self.inner.fit_lent();
        // Windows : la couche garde son échelle jusqu'au tampon neuf de mpv (`pip_win_flight.rs`).
        #[cfg(windows)]
        self.watch_pose_if_settled(cx);
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |_, window, cx| window.bounds_changed(cx));
        }
    }

    /// « Revenir au lecteur » : l'image regagne la place du lecteur (220 ms), puis il la reprend.
    pub(crate) fn grow_back(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        {
            let inset = crate::pip::geometry::PipFrame::of_platform().inset();
            let aspect = self.inner.picture_aspect();
            if let Some(pip) = self.inner.pip.as_ref() {
                self.last_pip_width = Some(pip.video_size().0);
            }
            let to = self
                .inner
                .host
                .main_view()
                .and_then(|main| crate::pip::player_picture(&main, None, aspect, inset));
            if let Some(to) = to {
                return self.animate_pip(to, GROW_MS, AfterMotion::Restore, cx);
            }
        }
        // Windows : l'image regagne la place de la vidéo dans la fenêtre principale (sans cadre).
        #[cfg(windows)]
        {
            if let Some(pip) = self.inner.pip.as_ref() {
                self.last_pip_width = Some(pip.video_size().0);
            }
            let aspect = self.inner.picture_aspect();
            let slot = self.inner.surface.as_deref().and_then(|surface| surface.frame());
            let to = self
                .inner
                .host
                .main_anchor()
                .and_then(|main| crate::pip::player_picture(main.hwnd(), slot, aspect));
            if let Some(to) = to {
                return self.animate_pip(to, GROW_MS, AfterMotion::Restore, cx);
            }
        }
        // Linux : la largeur est retenue pour le PiP suivant ; l'IMAGE s'envole vers le lecteur
        // (la fenêtre, une superposition, ne bouge pas), qui la reprend à l'arrivée (`pip_flight.rs`).
        #[cfg(target_os = "linux")]
        {
            if let Some(pip) = self.inner.pip.as_ref() {
                self.last_pip_width = Some(pip.video_size().0);
            }
            if self.fly_back(cx) {
                return;
            }
        }
        self.exit_pip(true, cx);
    }
}

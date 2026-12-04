//! La TAILLE choisie du PiP, côté lecteur : un cran de molette ou un changement de mode vise une
//! autre taille (`retarget_pip`) ; un bord tiré puis lâché (Linux : la poignée de la vue ; macOS,
//! Windows : les bords du système) la pose. La largeur de vidéo choisie par un GESTE est retenue
//! sur l'appareil (`pip/remembered.rs`) — jamais celle d'une image d'animation.
#![cfg_attr(not(any(target_os = "macos", windows)), allow(unused_imports))]

use gpui::Context;

use crate::contract::PipMode;
use crate::pip::geometry::{RESIZE_MS, SHRINK_MS};

use super::super::pip_motion::AfterMotion;
use super::super::player::Player;

impl Player {
    /// Un autre mode (épingler, détacher) ou une autre taille (molette) : la même largeur de vidéo,
    /// multipliée par `factor`, bornée par le mode. La largeur choisie à la molette est retenue.
    pub(super) fn retarget_pip(&mut self, docked: Option<bool>, factor: f64, cx: &mut Context<Self>) {
        // Linux : le bouton change de mode sur place (`pip_docked.rs`) ; la molette vise une taille
        // — dans la fenêtre de l'application (ancrée), sur l'écran où le compositeur l'a posée.
        #[cfg(target_os = "linux")]
        match docked {
            Some(docked) => self.switch_pip_mode(docked, cx),
            None => {
                if let Some(target) = self.pip_wheel_target(factor, cx) {
                    self.glide_pip_linux(target, cx);
                    self.remember_pip_width(cx);
                }
            }
        }
        #[cfg(any(target_os = "macos", windows))]
        if let Some(pip) = self.inner.pip.as_mut() {
            let mode = match docked {
                Some(true) => PipMode::Docked,
                Some(false) => PipMode::Floating,
                None => pip.mode(),
            };
            let (width, _) = pip.video_size();
            let target = pip.retarget(mode, (width * factor, 0.0));
            let ms = if docked.is_some() { SHRINK_MS } else { RESIZE_MS };
            self.animate_pip(target, ms, AfterMotion::Nothing, cx);
            if docked.is_none() {
                // La largeur VISÉE (la fenêtre, elle, glisse encore vers sa taille).
                let inset = 2.0 * crate::pip::geometry::PipFrame::of_platform().inset();
                self.last_pip_width = Some(target.width - inset);
                crate::pip::remembered::set_width(target.width - inset, cx);
            }
            if let Some(handle) = &self.pip_window {
                let _ = handle.update(cx, |view, _, cx| {
                    view.docked = mode == PipMode::Docked;
                    cx.notify();
                });
            }
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = (docked, factor, cx);
    }

    /// La largeur de vidéo du PiP ouvert, choisie par un geste : retenue pour le PiP suivant et
    /// d'un lancement à l'autre (`pip/remembered.rs`).
    pub(crate) fn remember_pip_width(&mut self, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        if let Some(pip) = self.inner.pip.as_ref() {
            let (width, _) = pip.video_size();
            self.last_pip_width = Some(width);
            crate::pip::remembered::set_width(width, cx);
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = cx;
    }

    /// Un bord tiré est lâché : la largeur choisie est retenue. macOS, Windows (les bords du
    /// système) : la fenêtre est reposée au ratio EXACT de l'image, dans les bornes de son mode.
    pub(super) fn pip_resize_ended(&mut self, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "macos", windows))]
        if let Some(pip) = self.inner.pip.as_mut() {
            let target = pip.settle_after_resize();
            pip.place(&target);
        }
        // Linux, ancrée : un bord lâché a pu déplacer la carte — sa place est retenue aussi.
        #[cfg(target_os = "linux")]
        self.pip_dropped(cx);
        self.remember_pip_width(cx);
    }
}

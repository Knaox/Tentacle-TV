//! Le PiP de Linux, côté lecteur. Un seul mode depuis le 05/12/2026 (demande de Damien : « supprime
//! le bouton ranger ») : ANCRÉ dans la fenêtre de l'application (`pip_docked.rs`), une carte posée
//! dans la page, où la main la porte, jamais hors d'elle. La superposition `layer-shell` d'avant
//! (un coin de l'écran, le bouton « détacher ») n'existe plus. Ce fichier porte ce qui sert la
//! carte : l'ouverture, la taille demandée, l'échange de tampon une fois la main posée. L'IMAGE
//! vole du lecteur à sa carte, et retour (`pip_flight.rs`).
//!
//! Changer de taille, en deux temps : la carte est posée tout de suite à sa nouvelle taille
//! (`resize_pip_linux` : elle est dans NOTRE fenêtre) ; la main posée (`SETTLE`), la sous-surface
//! redevient libre et mpv rend à la nouvelle taille — une seule chaîne d'images refaite par geste,
//! pas une par point tiré.

use std::time::Duration;

use gpui::{Context, SharedString};

use crate::contract::PipRequest;
use crate::pip::PipLabels;
use crate::pip::resize::Lead;
use crate::pip::rules::Box2;

use super::inner::Inner;
use super::player::Player;

/// Sans geste depuis ce délai, le changement de taille est posé : mpv rend à la nouvelle taille.
const SETTLE: Duration = Duration::from_millis(60);

/// Le PiP ancré dans la fenêtre de l'application (le seul mode).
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
            let (title, video) = (
                SharedString::from(labels.title.clone()),
                (request.width, request.height),
            );
            // Toujours ancrée dans la fenêtre de l'application, quel que soit le mode demandé (un
            // seul mode sous Linux : `rules::detaches`). Impossible : rien ne change, la lecture
            // reste au lecteur — jamais une superposition hors de la page.
            let _ = request.mode;
            self.open_pip_docked(video, title, None, cx);
        }
        true
    }

    /// Un cran de molette : la taille visée, dans la zone de la page.
    pub(crate) fn pip_wheel_target(&mut self, factor: f64) -> Option<Box2> {
        let pip = self.inner.pip.as_mut()?;
        let (width, _) = pip.video_size();
        Some(pip.retarget(pip.mode(), (width * factor, 0.0)))
    }

    /// La main tire un bord : elle demande une fenêtre de `width` × `height` points.
    pub(crate) fn pip_pulled(&mut self, lead: Lead, width: f64, height: f64, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.glide.take(); // la main reprend la taille : un glissement de molette s'arrête
        let to = pip.pulled(lead, (width, height));
        if (to.width, to.height) != pip.size() {
            self.resize_pip_linux(to, cx);
        }
    }

    /// La carte prend la taille de `to`, tout de suite : elle est dans NOTRE fenêtre, sans
    /// attendre le compositeur.
    pub(crate) fn resize_pip_linux(&mut self, to: Box2, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.request(&to);
        self.place_card(to, cx);
    }

    /// Le popup de la carte dit sa taille (`video/pip_popup.rs`).
    pub(crate) fn pip_configured(&mut self, width: f64, height: f64, _scale: f64, cx: &mut Context<Self>) {
        if self.inner.pip.is_some() {
            self.popup_configured(width, height, cx);
        }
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

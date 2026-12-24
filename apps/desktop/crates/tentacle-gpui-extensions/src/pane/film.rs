//! LES COULEURS d'une vue : la page prend celles de l'image qu'elle met en avant (la scène, l'arrivée la plus
//! avancée, la prochaine sortie), une carte celles de la sienne. Aucune image n'est demandée pour sa couleur : elle se
//! lit au décodage de ce qui est à l'écran (`theme::extract`), la vue la reprend dès qu'elle est sue.
use std::time::Duration;

use gpui::Context;
use tentacle_client::ViewImage;
use tentacle_gpui_kit::theme::{Skin, extract, film};

use super::Pane;
use crate::media;

/// Une couleur pas encore sue : on y revient, quelques fois.
const AGAIN: Duration = Duration::from_millis(450);
const TRIES: u8 = 8;

impl Pane {
    /// Les couleurs de cette image, si on les sait déjà.
    pub(crate) fn skin_of(&mut self, image: &ViewImage, cx: &mut Context<Self>) -> Option<Skin> {
        let url = media::shown_url(image, cx)?;
        let skin = extract::known(&url);
        if skin.is_none() {
            self.ui.skins_missing = true;
        }
        skin
    }

    /// Cette image est celle que la page met en avant (la première qui le dit l'emporte).
    pub(crate) fn feature(&mut self, image: Option<&ViewImage>, cx: &mut Context<Self>) {
        if self.ui.film.is_none()
            && let Some(url) = image.and_then(|image| media::shown_url(image, cx))
        {
            self.ui.film = Some(url);
            self.ui.after_skip = self.ui.skipped;
        }
    }

    /// La page s'éclaire de l'image mise en avant ; sans image, elle revient au thème.
    pub(super) fn light(&mut self, cx: &mut Context<Self>) {
        // Ce qui l'éclaire a pu défiler loin (une cale à sa place) : la page garde ses couleurs.
        let unsure = self.ui.after_skip || (self.ui.film.is_none() && self.ui.skipped);
        let film = match &self.ui.lit {
            Some(lit) if unsure => Some(lit.clone()),
            _ => self.ui.film.clone(),
        };
        match &film {
            Some(url) => film::show(Some(url.as_str()), cx),
            None if self.ui.lit.is_some() => film::clear(cx),
            None => {}
        }
        self.ui.lit = film;
    }

    pub(super) fn arm_skins(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.ui.skins_missing) {
            self.ui.skins_tries = 0;
            return;
        }
        if self.ui.skins_armed || self.ui.skins_tries >= TRIES {
            return;
        }
        self.ui.skins_armed = true;
        self.ui.skins_tries += 1;
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(AGAIN).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.ui.skins_armed = false;
                cx.notify();
            });
        })
        .detach();
    }
}

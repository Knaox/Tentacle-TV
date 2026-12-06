//! Le PiP de la vidéo PEINTE PAR GPUI (Linux, X11 — et Wayland avec une libmpv sans `wlhostvk`),
//! côté lecteur : la réduire n'ouvre aucune fenêtre (X11 refuse les popups de GPUI, et la vidéo n'a
//! pas de surface à prêter) — c'est une CARTE dans la fenêtre de l'application (`pip/inpage.rs`),
//! où la même place de la vidéo la peint à la taille de la carte. Mêmes avis qu'ailleurs
//! (`PipClosed`) : la scène revient au lecteur ou arrête la lecture.

use gpui::Context;

use crate::contract::{PipRequest, PlayerNotice};
use crate::pip::PipLabels;

use super::player::Player;

impl Player {
    /// La vidéo est-elle peinte par GPUI (son PiP est alors la carte dans la page) ?
    pub(crate) fn paints_video(&self) -> bool {
        self.inner.surface.as_deref().is_some_and(|s| s.renderer().is_some())
    }

    /// Réduit en carte dans la page (ou change sa largeur). `false` : ce n'est pas la vidéo peinte —
    /// le PiP du système s'en charge.
    pub(crate) fn enter_inpage_pip(
        &mut self,
        request: &PipRequest,
        labels: &PipLabels,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.paints_video() {
            return false;
        }
        let player = cx.entity().downgrade();
        crate::pip::inpage::open(player, request.width, labels.title.clone());
        self.inner.update(|s| s.pip_active = true);
        cx.notify();
        true
    }

    /// Ferme la carte : `restore` — « revenir au lecteur » (la scène rouvre sa route). `false` :
    /// aucune carte ouverte pour ce lecteur.
    pub(crate) fn exit_inpage_pip(&mut self, restore: bool, cx: &mut Context<Self>) -> bool {
        let Some(width) = crate::pip::inpage::close(cx.entity_id()) else {
            return false;
        };
        // Fermée sur place : sa largeur sert au PiP suivant (comme la fenêtre PiP).
        if !restore {
            self.last_pip_width = Some(width);
        }
        self.inner.update(|s| s.pip_active = false);
        self.inner.notice(PlayerNotice::PipClosed { restore });
        self.publish(cx);
        cx.refresh_windows();
        true
    }
}

//! Le SURVOL d'une carte : ce qu'il lance (aperçu, demandes au moteur) et ce qu'il montre.
use gpui::Context;

use super::TitleCard;
use crate::cards::hover::{REVEAL_IN, REVEAL_OUT};
use crate::cards::outside::OutsideAct;
use crate::cards::preview::drive::PreviewDrive;
use crate::{engine, theme};

impl TitleCard {
    pub(in crate::cards) fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered == hovered {
            return;
        }
        self.hovered = hovered;
        crate::cards::preview::trace::line(&self.model.key, || format!("survol {hovered}"));
        let target = if hovered { 1.0 } else { 0.0 };
        self.lift.go(target, theme::DURATION_CARD, theme::ease_out());
        if !hovered {
            self.star_hover = None;
            self.pointer = None;
            // `gateAfterClose` : la garde ne tombe qu'à une VRAIE sortie de la carte.
            if !self.pointer_inside {
                self.dismissed = false;
            }
        }
        if let Some(watcher) = self.watcher.clone() {
            let poster = self.model.poster_url.clone().filter(|_| hovered);
            cx.defer(move |cx| watcher(poster, cx));
        }
        self.sync_reveal();
        self.sync_open(cx);
        // Quittée sans s'être ouverte (une vignette, un mur) : sa bande-annonce n'est plus demandée.
        if !hovered && !self.is_open() {
            self.forget_trailer();
        }
        if hovered && !self.hand_back(OutsideAct::Aimed, cx) && engine::is_installed(cx) {
            self.ask_series_play(cx);
            self.ask_card_meta(cx);
        }
        self.prefetch_on_hold(hovered && engine::is_installed(cx), cx);
        if engine::is_installed(cx) {
            // Une carte sans aperçu (collection, musique) ne monte aucun pilote ; la page qu'on
            // quitte n'en ouvre plus.
            let leaving = crate::route::current(cx).path != self.born_path;
            let enabled = self
                .shared
                .read(cx)
                .preview_settings()
                .is_none_or(|settings| settings.enabled);
            // Une carte tranquille ne prépare rien : sa bande-annonce est un geste (`still`).
            let has_preview = self.aims_at().is_some() && !leaving && enabled && !self.still();
            if self.preview.is_none() && hovered && has_preview {
                self.preview = Some(Box::new(PreviewDrive::new(cx)));
            }
            // Le lecteur d'aperçu se préchauffe dès le survol, AVANT l'intention : son cœur est
            // prêt quand le flux arrive (la référence charge hls.js d'avance, D-5).
            if hovered
                && has_preview
                && let Some(port) = crate::cards::preview::port::port(cx)
            {
                port.warm(cx);
            }
            // Ce que voit le moteur : le survol, moins ce qui l'interdit (`engage.rs`).
            self.sync_engine(cx);
        }
        cx.notify();
    }

    /// Le survol de la carte (voile, étoiles, plateau) : le même avant et pendant sa bande-annonce.
    pub(in crate::cards) fn sync_reveal(&mut self) {
        let (target, duration) = if self.hovered {
            (1.0, REVEAL_IN)
        } else {
            (0.0, REVEAL_OUT)
        };
        self.reveal.go(target, duration, theme::ease_out());
    }
}

//! LA CARTE TRANQUILLE (24/12, Damien : « ça augmente la taille, ça me perturbe, j'arrive pas bien à voir les films »).
//! Dans une page qu'on parcourt (bibliothèques, Ma liste, favoris, recherche, catalogue d'une extension), une carte ne
//! change jamais de taille ni de place sous le pointeur, et rien ne s'ouvre ni ne se lance tout seul : un liseré, et
//! ses gestes au pied de l'image. Rien pendant un défilement, ni après tant que la main n'a pas bougé.
//!
//! La bande-annonce y est un GESTE : la carte se déroule alors comme dans une rangée (`open`), et se range quand on la
//! quitte. S'ouvrent d'elles-mêmes les cartes d'une rangée (`in_rail`) et d'une filmographie (`unrolls`).
use std::time::Duration;

use gpui::{Context, Window};

use super::TitleCard;
use super::preview::drive::PreviewDrive;
use super::preview::{gates, port};
use super::shared::feature_available;
use crate::engine;

/// Demandée, elle ne se range pas dès que la souris déborde : on la quitte vraiment.
pub(in crate::cards) const ASKED_GRACE: Duration = Duration::from_millis(450);

impl TitleCard {
    /// Rien n'y bouge tout seul.
    pub(crate) fn still(&self) -> bool {
        !self.in_rail && !self.unrolls
    }

    /// Une grille où elle s'ouvre d'elle-même, comme dans une rangée (la filmographie d'une personne).
    pub fn unrolls(mut self) -> Self {
        self.unrolls = true;
        self
    }

    /// Le survol peut-il commencer ? Pas pendant un défilement, ni sous une main immobile depuis.
    fn hand_is_here(&self, cx: &mut Context<Self>) -> bool {
        let gates = gates::gates(cx);
        let gates = gates.read(cx);
        !gates.is_scrolling() && gates.hand_moved()
    }

    /// Le pointeur est sur une carte qui n'est pas survolée : est-ce la page qui a glissé dessous, ou une main qui la
    /// vise ? GPUI dit le survol une seule fois ; le mouvement suivant décide.
    pub(super) fn wakes(&self, cx: &mut Context<Self>) -> bool {
        self.still() && !self.card_hover && self.hand_is_here(cx)
    }

    /// L'entrée du pointeur ne compte pas : la page défile.
    pub(super) fn sleeps(&self, cx: &mut Context<Self>) -> bool {
        self.still() && !self.hovered && !self.hand_is_here(cx)
    }

    /// La page se met à défiler : le liseré et les gestes s'en vont, l'affiche reste seule.
    pub(super) fn calm_down(&mut self, cx: &mut Context<Self>) {
        if self.still() && self.hovered && !self.asked && !self.context_menu_open() {
            self.card_hover = false;
            self.set_hovered(false, cx);
        }
    }

    /// « Bande-annonce » a-t-il sa place parmi ses gestes ? Pas pour un titre dont on sait déjà qu'il n'en a pas.
    pub(super) fn offers_trailer(&self, cx: &gpui::App) -> bool {
        let Some(subject) = self.aims_at().filter(|_| self.still()) else {
            return false;
        };
        port::port(cx).is_some()
            && feature_available(cx, "discovery.trailerPreview")
            && !self.shared.read(cx).has_no_trailer(&subject)
    }

    /// Demandée, et le serveur n'en a pas : la carte ouverte le dit au lieu de rester muette.
    pub(in crate::cards) fn trailer_missing(&self, cx: &gpui::App) -> Option<String> {
        let subject = self.aims_at().filter(|_| self.asked)?;
        let missing = self.shared.read(cx).has_no_trailer(&subject);
        missing.then(|| crate::i18n::tr("trailerPreview:none"))
    }

    /// Le geste « Bande-annonce » ; sur un mur, où la vidéo flotte au-dessus du bouton resté là, le même geste la range.
    pub(in crate::cards) fn ask_trailer(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if !engine::is_installed(cx) {
            return;
        }
        self.asked = !self.asked;
        self.dismissed = false;
        if self.preview.is_none() {
            self.preview = Some(Box::new(PreviewDrive::new(cx)));
        }
        if let Some(port) = port::port(cx) {
            port.warm(cx);
        }
        self.sync_engine(cx);
        cx.notify();
    }

    pub(crate) fn asked(&self) -> bool {
        self.asked
    }

    /// Rangée : le prochain survol est de nouveau tranquille.
    pub(in crate::cards) fn forget_trailer(&mut self) {
        self.asked = false;
    }
}

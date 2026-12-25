//! Les GESTES d'une carte : ouvrir la fiche ou lancer la lecture, et ce que son plateau fait —
//! Ma liste, favori, vu (optimistes : l'état bascule tout de suite, le moteur l'écrit, un refus
//! le rend), la note.
use gpui::{Context, Window};
use tentacle_client::{CardStatusKind, UserDataToggle};

use super::ask;
use super::card::{CardShape, TitleCard};
use super::outside::OutsideAct;
use super::shared::rating_identity;
use super::tray::{TrayAction, slot};
use crate::{engine, route};

impl TitleCard {
    /// L'adresse de la fiche (la saison du dernier ajout pour une carte regroupée).
    pub(super) fn detail_path(&self) -> String {
        format!("/media/{}{}", self.model.item.id, self.model.detail_query)
    }

    pub(super) fn play_path(&self) -> String {
        format!("/watch/{}", self.model.item.id)
    }

    /// Lire CE titre : la carte remise au lecteur (titre et décor sur son écran de chargement).
    pub(super) fn play(&self, cx: &mut Context<Self>) {
        self.depart(self.model.item.id.clone(), cx);
        crate::arrival::hand_over(cx, &self.model.item.id, self.model().clone());
        route::navigate(self.play_path().as_str(), cx);
    }

    /// Dit d'où part le titre `id` : la carte telle qu'on la voit, et sa place au repos.
    fn depart(&self, id: String, cx: &mut Context<Self>) {
        let Some(bounds) = self.anchor.get() else { return };
        let origin = crate::arrival::Origin::of(id, bounds).resting(gpui::Bounds::new(bounds.origin, self.rest_size()));
        crate::arrival::depart(cx, origin);
    }

    /// Ouvre la fiche : la place de la carte est posée AVANT la navigation — la fiche s'ouvre depuis elle, et s'y
    /// repliera (`arrival::Origin`).
    pub(super) fn open_details(&mut self, cx: &mut Context<Self>) {
        self.depart(self.model.item.id.clone(), cx);
        // La carte remise à la fiche (titre, affiche, décor tout de suite), qui la rend au lecteur.
        crate::arrival::hand_over(cx, &self.model.item.id, self.model().clone());
        route::navigate(self.detail_path().as_str(), cx);
    }

    /// Le clic de la carte : la fiche pour une affiche, la lecture pour une vignette.
    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        if self.outside.is_some() {
            // Son hôte peut porter un clic à lui autour d'elle : un seul des deux ouvre.
            if self.leads_somewhere() {
                cx.stop_propagation();
                self.hand_back(OutsideAct::Open, cx);
            }
            return;
        }
        match self.shape {
            CardShape::Landscape if !self.detail_click => self.play(cx),
            _ => self.open_details(cx),
        }
    }

    /// Un geste du plateau.
    pub(super) fn act(&mut self, action: TrayAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            TrayAction::Trailer => self.ask_trailer(window, cx),
            // Une série : l'épisode entamé ou le premier non vu (`PosterTile`) ; vue en entier, ou
            // pas encore su, sa fiche.
            TrayAction::Play if self.model.item.r#type == "Series" => {
                match self.series_play.as_ref().and_then(|play| play.episode_id.clone()) {
                    Some(episode) => {
                        self.depart(episode.clone(), cx);
                        route::navigate(format!("/watch/{episode}").as_str(), cx);
                    }
                    None => self.open_details(cx),
                }
            }
            TrayAction::Play => self.play(cx),
            TrayAction::Details => self.open_details(cx),
            TrayAction::Toggle(kind) => self.toggle(kind, cx),
            TrayAction::Offline => self.keep_offline(cx),
            TrayAction::RemoveFromDevice => super::prefetch::remove_from_device(&self.model.item, cx),
            // La page qui tient la carte la retire et le dit au moteur.
            TrayAction::Dismiss => cx.emit(super::card::CardDismissed {
                key: self.model.item.id.clone(),
            }),
            TrayAction::Request => {}
        }
    }

    /// Ma liste, favori, vu : l'état bascule TOUT DE SUITE, le moteur l'écrit ; un refus le rend.
    pub(super) fn toggle(&mut self, kind: CardStatusKind, cx: &mut Context<Self>) {
        let index = slot(kind);
        let on = !self.states[index];
        self.states[index] = on;
        cx.notify();
        let (toggle, target) = match kind {
            CardStatusKind::Watchlist => (UserDataToggle::Watchlist, self.model.list_target_id.clone()),
            CardStatusKind::Favorite => (UserDataToggle::Favorite, self.model.list_target_id.clone()),
            CardStatusKind::Watched => (UserDataToggle::Played, self.model.item.id.clone()),
        };
        // « Vu » annulé : la position de lecture, que Jellyfin a effacée, revient avec (`ask::resume_at`).
        let undone = kind == CardStatusKind::Watched && !on;
        let place = ask::place_of(&self.model.item).filter(|_| undone);
        // Ma liste laisse partir un titre vu : l'annuler l'y remet.
        let relisted = undone && std::mem::take(&mut self.left_list);
        if kind == CardStatusKind::Watched && on {
            self.left_list = self.states[slot(CardStatusKind::Watchlist)];
        }
        if relisted {
            self.states[slot(CardStatusKind::Watchlist)] = true;
        }
        let list_target = self.model.list_target_id.clone();
        let client = engine::client(cx);
        cx.spawn(async move |card, cx| {
            if ask::set_user_data(&client, toggle, &target, on).await.is_ok() {
                if relisted {
                    let _ = ask::set_user_data(&client, UserDataToggle::Watchlist, &list_target, true).await;
                }
                let free = cx.update(|cx| !crate::playback::film_open(cx));
                if let Some(seconds) = place.filter(|_| free) {
                    ask::resume_at(&client, &target, seconds).await;
                }
            } else {
                let _ = card.update(cx, |card, cx| {
                    card.states[index] = !on;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Un demi-cran d'étoile cliqué : la note part au moteur (ou se retire si c'est déjà elle).
    pub(super) fn rate(&mut self, score: u8, cx: &mut Context<Self>) {
        if self.hand_back(OutsideAct::Rate(score), cx) {
            return;
        }
        let Some(identity) = rating_identity(&self.model) else {
            return;
        };
        let item_id = self.model.item.id.clone();
        self.shared
            .update(cx, |shared, cx| shared.pick_rating(identity, score, item_id, cx));
    }
}

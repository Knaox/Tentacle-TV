//! LES GESTES de la scène : lire, ouvrir la fiche, Ma liste, favori, vu, garder hors ligne, noter, « Ne
//! plus me proposer ». Un état bascule tout de suite, le moteur l'écrit, un refus le rend.
use gpui::Context;
use tentacle_client::{
    CardStatusKind, DiscoveryIntent, DiscoveryRecoIntent, HeroPlay, LibraryIntent, RecoFeedbackAction,
    RemoteDataIntent, UserDataToggle,
};
use tentacle_gpui_kit::cards::shared::rating_identity;
use tentacle_gpui_kit::cards::tray::slot;
use tentacle_gpui_kit::{arrival, cards, engine, route};

use super::Scene;
use super::title::SceneTitle;

/// La carte du titre remise à la page ouverte (son titre, son décor tout de suite), si l'adresse vise bien
/// ce titre : la fiche d'une série n'est pas celle de son épisode.
fn hand_over(title: &SceneTitle, id: &str, cx: &mut Context<Scene>) {
    if title.card.item.id == id {
        arrival::hand_over(cx, id, title.card.clone());
    }
}

impl Scene {
    pub(super) fn play(&mut self, cx: &mut Context<Self>) {
        let Some(title) = self.title().cloned() else {
            return;
        };
        let (id, page) = match &title.play {
            HeroPlay::Watch(id) => (id, "watch"),
            HeroPlay::Detail(id) => (id, "media"),
        };
        hand_over(&title, id, cx);
        route::navigate(format!("/{page}/{id}").as_str(), cx);
    }

    pub(super) fn open_details(&mut self, cx: &mut Context<Self>) {
        if let Some(title) = self.title().cloned() {
            hand_over(&title, &title.detail_id, cx);
            route::navigate(format!("/media/{}", title.detail_id).as_str(), cx);
        }
    }

    pub(super) fn keep_offline(&self, cx: &mut Context<Self>) {
        if let Some(title) = self.title() {
            cards::keep_offline(&title.card.item, cx);
        }
    }

    pub(super) fn toggle(&mut self, id: &str, kind: CardStatusKind, cx: &mut Context<Self>) {
        let Some(title) = self.titles.find(id).cloned() else {
            return;
        };
        let (at, mut states) = (slot(kind), self.states_of(&title));
        states[at] = !states[at];
        let on = states[at];
        self.states.insert(title.id.clone(), states);
        cx.notify();
        let (toggle, target) = match kind {
            CardStatusKind::Watchlist => (UserDataToggle::Watchlist, title.card.list_target_id.clone()),
            CardStatusKind::Favorite => (UserDataToggle::Favorite, title.card.list_target_id.clone()),
            CardStatusKind::Watched => (UserDataToggle::Played, title.id.clone()),
        };
        let client = engine::client(cx);
        cx.spawn(async move |scene, cx| {
            let intent = RemoteDataIntent::SetUserData {
                toggle,
                item_id: target,
                on,
            };
            if client.ask(LibraryIntent::RemoteData(intent)).await.is_err() {
                let _ = scene.update(cx, |scene, cx| {
                    if let Some(states) = scene.states.get_mut(&title.id) {
                        states[at] = !on;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Un cran d'étoile : la note part au moteur, ou se retire si c'est déjà elle.
    pub(super) fn rate(&mut self, score: u8, cx: &mut Context<Self>) {
        let Some((identity, id)) = self
            .title()
            .and_then(|title| Some((rating_identity(&title.card)?, title.id.clone())))
        else {
            return;
        };
        self.shared
            .update(cx, |shared, cx| shared.pick_rating(identity, score, id, cx));
    }

    /// « Ne plus me proposer » : le titre sort aussitôt, le moteur le dit (au serveur, ou en direct aux
    /// préférences du compte), l'accueil et « Pour vous » se redemanderont.
    pub(super) fn dismiss(&mut self, cx: &mut Context<Self>) {
        let Some(title) = self.title().cloned() else {
            return;
        };
        let Some(key) = title.reco_key else {
            return;
        };
        if let Some(next) = self.titles.turned(&title.id, 1).map(|next| next.id.clone()) {
            self.show(&next, cx);
        }
        self.dismissed.push(key.clone());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |_, cx| {
            let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoFeedback {
                item_key: key,
                action: RecoFeedbackAction::Dismissed,
            });
            let _ = client.ask(intent).await;
            cx.update(|cx| {
                engine::invalidate(cx, &engine::QueryKey::new("home.page", &()));
                engine::invalidate(cx, &engine::QueryKey::new("reco.page", &()));
            });
        })
        .detach();
    }
}

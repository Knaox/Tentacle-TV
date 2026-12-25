//! Les GESTES de la vue liste : Lire (une série : l'épisode entamé ou le premier non vu, sinon sa fiche),
//! Retirer, optimiste, annoncé par un avis qui propose « Annuler » ; et « LANCER LA SOIRÉE », qui lit les
//! titres montrés à la suite (`playback::evening`, que le lecteur suit).
use gpui::{App, Context};
use tentacle_client::{CardModel, Client};
use tentacle_gpui_kit::cards::ask::series_play;
use tentacle_gpui_kit::cards::card_title;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::playback::evening::{self, EveningTitle};
use tentacle_gpui_kit::{arrival, engine, i18n, route, t};

use super::{ListPage, absent};

/// Une soirée ne va pas plus loin.
const EVENING_MOST: usize = 40;

/// « Lire » un titre de la bibliothèque.
pub(crate) fn play_title(card: &CardModel, cx: &mut App) {
    let item = &card.item;
    if item.r#type != "Series" {
        arrival::hand_over(cx, &item.id, card.clone());
        route::navigate(format!("/watch/{}", item.id).as_str(), cx);
        return;
    }
    let (client, series_id, detail) = (engine::client(cx), item.id.clone(), card.detail_query.clone());
    cx.spawn(async move |cx| {
        let target = series_play(&client, &series_id).await.and_then(|play| play.episode_id);
        cx.update(|cx| match target {
            Some(episode) => route::navigate(format!("/watch/{episode}").as_str(), cx),
            None => route::navigate(format!("/media/{series_id}{detail}").as_str(), cx),
        });
    })
    .detach();
}

/// Ce que la soirée lit d'un titre : le film, l'épisode, ou celui qu'une série attend (vue en entier : rien).
async fn evening_title(client: Client, card: CardModel) -> Option<EveningTitle> {
    let item = &card.item;
    let series = item.r#type == "Series";
    let item_id = if series {
        series_play(&client, &item.id).await?.episode_id?
    } else {
        item.id.clone()
    };
    Some(EveningTitle {
        item_id,
        name: item.name.clone(),
        series: item.series_name.clone(),
        image: card.banner_url.clone().or_else(|| card.poster_url.clone()),
    })
}

impl ListPage {
    /// Lit les titres montrés, dans l'ordre montré ; ceux qui sont vus n'en sont pas, sauf si l'on ne montre
    /// qu'eux.
    pub(super) fn start_evening(&mut self, cx: &mut Context<Self>) {
        let watched_only = self.query.stage == "watched";
        let cards: Vec<CardModel> = (self.shown(cx).iter())
            .map(|card| card.read(cx).model().clone())
            // Un titre à la demande n'a encore rien à lire.
            .filter(|card| absent::key_of(card).is_none())
            .filter(|card| watched_only || card.watch_status != tentacle_client::WatchStatus::Watched)
            .take(EVENING_MOST)
            .collect();
        let client = engine::client(cx);
        cx.spawn(async move |_, cx| {
            // Les séries demandent chacune leur épisode : toutes ensemble.
            let asked: Vec<_> = (cards.into_iter())
                .map(|card| {
                    let client = client.clone();
                    cx.spawn(async move |_| evening_title(client, card).await)
                })
                .collect();
            let mut titles = Vec::with_capacity(asked.len());
            for one in asked {
                titles.extend(one.await);
            }
            cx.update(|cx| match titles.first().map(|title| title.item_id.clone()) {
                Some(first) => {
                    evening::start(titles);
                    route::navigate(format!("/watch/{first}").as_str(), cx);
                }
                None => toast::show(cx, t!("mue:library.nothingUnseen")),
            });
        })
        .detach();
    }

    /// Retire le titre (la SÉRIE d'un épisode montré à sa place ; un titre à la demande, de ce que le serveur retient) :
    /// la tuile part tout de suite ; un refus la rend ; « Annuler » le remet.
    pub(super) fn remove(&mut self, card: &CardModel, cx: &mut Context<Self>) {
        let (list, target) = (self.list, card.list_target_id.clone());
        let face = absent::key_of(card).map(|_| absent::face_of(card));
        self.removed.insert(target.clone());
        cx.notify();
        let client = engine::client(cx);
        let title = i18n::tr_with("watchlist:removed", &[("title", card_title(card))]);
        let page = cx.entity().downgrade();
        let undo = (client.clone(), target.clone(), face.clone(), page.clone());
        toast::show_with_action(cx, title, i18n::tr("watchlist:undo"), move |cx| {
            let (client, target, face, page) = undo.clone();
            cx.spawn(async move |cx| {
                if absent::write(&client, list, &target, face, true).await {
                    page.update(cx, |page, cx| page.give_back(&target, cx)).ok();
                }
            })
            .detach();
        });
        cx.spawn(async move |_, cx| {
            if !absent::write(&client, list, &target, face, false).await {
                page.update(cx, |page, cx| page.give_back(&target, cx)).ok();
            }
        })
        .detach();
    }

    /// Le titre est de nouveau dans la liste.
    pub(super) fn give_back(&mut self, target: &str, cx: &mut Context<Self>) {
        self.removed.remove(target);
        cx.notify();
    }
}

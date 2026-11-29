//! Les GESTES de la vue liste — `useWatchlistActions.ts` du web : Lire (une série : l'épisode
//! entamé ou le premier non vu, sinon sa fiche) et Retirer, optimiste, annoncé par un avis qui
//! propose « Annuler » (`WatchlistUndoToast`).
use gpui::Context;
use tentacle_client::{CardModel, UserDataToggle};
use tentacle_gpui_kit::cards::ask::{series_play, set_user_data};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{arrival, engine, i18n, route};

use super::ListPage;

impl ListPage {
    pub(super) fn play(&mut self, card: &CardModel, cx: &mut Context<Self>) {
        let item = &card.item;
        if item.r#type != "Series" {
            arrival::hand_over(cx, &item.id, card.clone());
            route::navigate(format!("/watch/{}", item.id).as_str(), cx);
            return;
        }
        let (client, series_id, detail) = (engine::client(cx), item.id.clone(), card.detail_query.clone());
        cx.spawn(async move |_, cx| {
            let target = series_play(&client, &series_id).await.and_then(|play| play.episode_id);
            cx.update(|cx| match target {
                Some(episode) => route::navigate(format!("/watch/{episode}").as_str(), cx),
                None => route::navigate(format!("/media/{series_id}{detail}").as_str(), cx),
            });
        })
        .detach();
    }

    /// Retire le titre (la SÉRIE d'un épisode montré à sa place) : la tuile part tout de suite ;
    /// un refus la rend ; « Annuler » le remet.
    pub(super) fn remove(&mut self, card: &CardModel, cx: &mut Context<Self>) {
        let target = card.list_target_id.clone();
        self.removed.insert(target.clone());
        cx.notify();
        let client = engine::client(cx);
        let title = i18n::tr_with(
            "watchlist:removed",
            &[("title", tentacle_gpui_kit::cards::card_title(card))],
        );
        let page = cx.entity().downgrade();
        let undo_client = client.clone();
        let undo_target = target.clone();
        let undo_page = page.clone();
        toast::show_with_action(cx, title, i18n::tr("watchlist:undo"), move |cx| {
            let (client, target, page) = (undo_client.clone(), undo_target.clone(), undo_page.clone());
            cx.spawn(async move |cx| {
                if set_user_data(&client, UserDataToggle::Watchlist, &target, true)
                    .await
                    .is_ok()
                {
                    page.update(cx, |page, cx| {
                        page.removed.remove(&target);
                        cx.notify();
                    })
                    .ok();
                }
            })
            .detach();
        });
        cx.spawn(async move |_, cx| {
            if set_user_data(&client, UserDataToggle::Watchlist, &target, false)
                .await
                .is_err()
            {
                page.update(cx, |page, cx| {
                    page.removed.remove(&target);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}

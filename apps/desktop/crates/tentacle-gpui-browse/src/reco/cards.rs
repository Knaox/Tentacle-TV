//! Les CARTES DU KIT des recommandations de la bibliothèque : une seule demande au moteur pour
//! tous les titres de la page qui n'ont pas encore leur carte (`cardsByIds`), puis une `TitleCard`
//! par titre (survol, plateau, étoiles, aperçu : le travail d'`accueil`). Tant qu'elle n'est pas
//! là, l'affiche simple tient sa place. Le plateau est celui de la variante `reco` : son « Ne plus me
//! proposer » (`CardDismissed`, l'identifiant Jellyfin) retrouve la clé de reco du titre et part aussitôt.
use std::collections::HashMap;

use gpui::{Context, prelude::*};
use tentacle_client::{
    CardModel, CardsAnswerRemote, CardsIntentRemote, Client, LibraryAnswer, LibraryIntent, RecoRowView, Refused,
};
use tentacle_gpui_kit::cards::{CardCaption, CardDismissed, CardShape, TitleCard};
use tentacle_gpui_kit::engine;

use super::RecoPage;
use crate::ask::ROW_IMAGES;

pub(crate) async fn cards_by_ids(client: Client, ids: Vec<String>) -> Result<Vec<CardModel>, Refused> {
    let intent = CardsIntentRemote::CardsByIds {
        ids,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::CardsByIds(cards)) => Ok(cards),
        _ => Err(Refused::internal()),
    }
}

impl RecoPage {
    /// Les cartes des titres de la bibliothèque de ces rangées, demandées une fois.
    pub(super) fn want_cards(&mut self, rows: &[&RecoRowView], cx: &mut Context<Self>) {
        // Identifiant Jellyfin → clé de reco (`movie:603`), celle que le retour au serveur attend.
        let keys: HashMap<String, String> = rows
            .iter()
            .flat_map(|row| row.items.iter())
            .filter_map(|card| Some((card.jellyfin_item_id.clone()?, card.key.clone())))
            .filter(|(id, _)| self.asked.insert(id.clone()))
            .collect();
        let ids: Vec<String> = keys.keys().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let Ok(models) = cards_by_ids(client, ids).await else {
                return;
            };
            let _ = page.update(cx, |page, cx| {
                // Leur durée nourrit « Combien de temps avez-vous ? », sans rien redemander.
                page.time.update(cx, |time, cx| time.suggest(&models, cx));
                for model in models {
                    let id = model.item.id.clone();
                    let card = cx.new(|cx| {
                        TitleCard::new(model, CardShape::Poster, cx)
                            .caption(CardCaption::Row)
                            .variant_reco()
                            .in_rail()
                    });
                    if let Some(key) = keys.get(&id).cloned() {
                        cx.subscribe(&card, move |page: &mut RecoPage, _, _: &CardDismissed, cx| {
                            page.dismiss(key.clone(), cx);
                        })
                        .detach();
                    }
                    page.cards.insert(id, card);
                }
                cx.notify();
            });
        })
        .detach();
    }
}

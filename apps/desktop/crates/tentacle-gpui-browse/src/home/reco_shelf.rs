//! UNE RANGÉE « POUR VOUS » SUR L'ACCUEIL — `HomeRecoRow` : les mêmes cartes que la page « Pour vous »
//! (`RecoCard`) : un titre de la bibliothèque est la CARTE DU KIT, variante `reco` (survol, plateau,
//! étoiles, « Ne plus me proposer »), un titre absent la carte des titres absents ; tant que la carte
//! du kit n'est pas là, l'affiche simple tient sa place. Un titre écarté sort tout de suite, le
//! moteur le dit au serveur et la page se relit.
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{AnyElement, AppContext, Context, Entity, IntoElement, Window};
use tentacle_client::{DiscoveryIntent, DiscoveryRecoIntent, RecoFeedbackAction, RecoRowView};
use tentacle_gpui_kit::cards::{CardCaption, CardDismissed, CardShape, TitleCard};
use tentacle_gpui_kit::engine;

use super::HomeRow;

/// Les cartes du kit des titres de la bibliothèque, ceux déjà demandés, ceux écartés ici.
#[derive(Default)]
pub(super) struct RecoShelf {
    known: HashMap<String, Entity<TitleCard>>,
    asked: HashSet<String>,
    dismissed: Vec<String>,
}

impl HomeRow {
    pub(super) fn reco_shelf(
        &mut self,
        row: &RecoRowView,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.want_reco_cards(row, cx);
        let home = cx.entity().downgrade();
        let dismiss: crate::reco::Dismiss = Rc::new(move |key, cx| {
            let _ = home.update(cx, |row, cx| row.dismiss_reco(key, cx));
        });
        let shelf = &self.shelf;
        let known = (&shelf.known, shelf.dismissed.as_slice(), &dismiss);
        crate::reco::reco_row_with(row, width, known, window, cx).into_any_element()
    }

    /// Les titres de la bibliothèque de la rangée qui n'ont pas encore leur carte : une demande.
    fn want_reco_cards(&mut self, row: &RecoRowView, cx: &mut Context<Self>) {
        let keys: HashMap<String, String> = row
            .items
            .iter()
            .filter_map(|card| Some((card.jellyfin_item_id.clone()?, card.key.clone())))
            .filter(|(id, _)| self.shelf.asked.insert(id.clone()))
            .collect();
        if keys.is_empty() {
            return;
        }
        let (client, ids) = (engine::client(cx), keys.keys().cloned().collect());
        cx.spawn(async move |home, cx| {
            let Ok(models) = crate::reco::cards_by_ids(client, ids).await else {
                return;
            };
            let _ = home.update(cx, |home, cx| {
                for model in models {
                    let id = model.item.id.clone();
                    let card = cx.new(|cx| {
                        TitleCard::new(model, CardShape::Poster, cx)
                            .caption(CardCaption::Row)
                            .variant_reco()
                    });
                    if let Some(key) = keys.get(&id).cloned() {
                        cx.subscribe(&card, move |home: &mut HomeRow, _, _: &CardDismissed, cx| {
                            home.dismiss_reco(key.clone(), cx);
                        })
                        .detach();
                    }
                    home.shelf.known.insert(id, card);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// « Ne plus me proposer » : le titre sort aussitôt, le moteur le dit au serveur, la page se relit.
    fn dismiss_reco(&mut self, key: String, cx: &mut Context<Self>) {
        self.shelf.dismissed.push(key.clone());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |home, cx| {
            let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoFeedback {
                item_key: key,
                action: RecoFeedbackAction::Dismissed,
            });
            let _ = client.ask(intent).await;
            let _ = home.update(cx, |home, cx| {
                engine::invalidate(cx, &crate::reco::page_key());
                home.reco.reload(cx, |home| &mut home.reco, crate::reco::reco_view);
            });
        })
        .detach();
    }
}

//! UNE RANGÉE « POUR VOUS » SUR L'ACCUEIL — `HomeRecoRow` : les mêmes cartes que la page « Pour vous »
//! (`RecoCard`) : un titre de la bibliothèque est la CARTE DU KIT, variante `reco` (elle s'ouvre comme les autres : volet,
//! étoiles, « Ne plus me proposer »), un titre absent la carte des titres absents ; tant que la carte
//! du kit n'est pas là, l'affiche simple tient sa place. Un titre écarté sort tout de suite, le
//! moteur le dit au serveur et la page se relit.
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, IntoElement, ScrollHandle, SharedString, Window, div, prelude::*, px};
use tentacle_client::{DiscoveryIntent, DiscoveryRecoIntent, RecoFeedbackAction, RecoRowView};
use tentacle_gpui_kit::cards::sizes::ROW_GAP;
use tentacle_gpui_kit::cards::{CardCaption, CardDismissed, CardShape, TitleCard};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::rail::{self, follow::Follower};
use tentacle_gpui_kit::wheel::HorizontalTrack;

use super::HomeRow;

/// Les cartes du kit des titres de la bibliothèque, ceux déjà demandés, ceux écartés ici.
#[derive(Default)]
pub(super) struct RecoShelf {
    known: HashMap<String, Entity<TitleCard>>,
    asked: HashSet<String>,
    dismissed: Vec<String>,
    scroll: ScrollHandle,
    follow: Follower,
}

impl HomeRow {
    pub(super) fn reco_shelf(&mut self, row: &RecoRowView, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.want_reco_cards(row, cx);
        let absent = row.items.iter().filter(|card| card.jellyfin_item_id.is_none());
        crate::titles::store::want(absent.map(|card| card.key.clone()), cx);
        let home = cx.entity().downgrade();
        let dismiss: crate::reco::Dismiss = Rc::new(move |key, cx| {
            let _ = home.update(cx, |row, cx| row.dismiss_reco(key, cx));
        });
        let width = rail::card_width(CardShape::Poster, self.size, window);
        let stride = width + ROW_GAP;
        let mut opened = None;
        let mut cards: Vec<AnyElement> = Vec::new();
        for card in row
            .items
            .iter()
            .filter(|card| !self.shelf.dismissed.contains(&card.key))
        {
            let reason = crate::reco::reason_line(card).map(|line| div().w(px(width)).child(line));
            let entity = card.jellyfin_item_id.as_ref().and_then(|id| self.shelf.known.get(id));
            let cell = match (entity, card.jellyfin_item_id.is_some()) {
                (Some(entity), _) => {
                    let (open, wide) = entity.update(cx, |title, cx| {
                        title.set_width(px(width), cx);
                        (title.is_open(), f32::from(title.open_width()))
                    });
                    if open {
                        opened = Some((cards.len(), wide));
                    }
                    entity.clone().into_any_element()
                }
                // Sa carte arrive : l'affiche seule tient la place.
                (None, true) => crate::reco::reco_card(&row.key, card, width).into_any_element(),
                (None, false) => {
                    let tile = crate::reco::absent_card(&row.key, card, width, Some(&dismiss), window, cx);
                    div().w(px(width)).child(tile).into_any_element()
                }
            };
            cards.push(div().flex_none().child(cell).children(reason).into_any_element());
        }
        self.shelf.follow.step(&self.shelf.scroll, opened, stride, window);
        let track = div()
            .id(SharedString::from(format!("reco-track-{}", row.key)))
            .flex()
            .gap(px(ROW_GAP))
            .pt(px(rail::TRACK_TOP))
            .pb(px(rail::TRACK_FOOT))
            .pl(rail::GUTTER_LEFT)
            .pr(rail::GUTTER_RIGHT)
            .horizontal_track()
            .track_scroll(&self.shelf.scroll)
            .children(cards);
        let title = SharedString::from(crate::reco::row_title(row));
        div()
            .w_full()
            .mb(px(rail::ROW_FOOT))
            .child(rail::row_header_animated(&row.key, title, None, None, window, cx))
            .child(rail::arrows::with_arrows(
                format!("reco-arrows-{}", row.key),
                &self.shelf.scroll,
                track,
                window,
                cx,
            ))
            .into_any_element()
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
                            .in_rail()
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

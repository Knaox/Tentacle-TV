//! LA RANGÉE TENUE — rien ne bouge sous le curseur (H-30, `heldRowView` de la référence, règle du
//! moteur `held_row_view`). Tant qu'on survole la rangée, elle garde les cartes de sa PHOTOGRAPHIE,
//! prise au premier instant du survol : un geste qui la ferait partir (« vu » dans Reprendre, le cœur
//! décoché dans Mes favoris, Ma liste retirée) ne la retire qu'au LÂCHER, et ce qui arrive pendant le
//! survol attend aussi. Chaque carte gardée prend sa dernière version (progression, marqueurs) ;
//! une carte que la liste a perdue garde la dernière qu'on lui a vue.
//!
//! Le menu du clic droit en déborde sans la lâcher (`cards::parting`).
use std::collections::HashMap;

use gpui::{AppContext, Context, Entity};
use tentacle_client::{CardModel, held_row_view};

use super::Rail;
use crate::cards::TitleCard;
use crate::cards::parting::{Holds, Parting};

#[derive(Default)]
pub(super) struct Hold {
    /// Les cartes telles que la liste les donne (la dernière version).
    latest: Vec<CardModel>,
    /// La photographie, le temps du survol.
    frozen: Option<Vec<CardModel>>,
    /// La dernière version vue de chaque carte, le temps du survol.
    last_seen: HashMap<String, CardModel>,
    /// La main est partie par un menu : la rangée attend de la voir bouger ailleurs.
    pub(super) parting: Parting,
}

impl Rail {
    /// Les cartes de la rangée : tenue, elle les reçoit sans bouger ; sinon une carte déjà là (même
    /// clé) garde son entité (et son survol), une nouvelle naît, une partie s'en va.
    pub fn set_cards(&mut self, models: Vec<CardModel>, cx: &mut Context<Self>) {
        self.follow_cards(&models, cx);
    }

    /// Les mêmes, relues à chaque rendu d'une page : rien n'est copié tant qu'elles n'ont pas changé.
    pub fn follow_cards(&mut self, models: &[CardModel], cx: &mut Context<Self>) {
        if self.hold.latest == models {
            return;
        }
        let models = models.to_vec();
        if self.hold.frozen.is_some() {
            for model in &models {
                self.hold.last_seen.insert(model.key.clone(), model.clone());
            }
        }
        self.hold.latest = models;
        self.show_held(cx);
    }

    fn show_held(&mut self, cx: &mut Context<Self>) {
        let hold = &self.hold;
        let held = hold.frozen.is_some();
        let models = held_row_view(
            &hold.latest,
            hold.frozen.as_deref(),
            held,
            |model| model.key.clone(),
            &hold.last_seen,
        );
        self.apply_cards(models, cx);
    }

    fn apply_cards(&mut self, models: Vec<CardModel>, cx: &mut Context<Self>) {
        if self.cards.is_empty() && !models.is_empty() {
            crate::comeback::track(&self.id, &self.scroll, cx);
        }
        // Les mêmes cartes, aux mêmes modèles : rien à faire (appelé à chaque rendu de la rangée).
        if models.len() == self.cards.len()
            && models
                .iter()
                .zip(&self.cards)
                .all(|(model, card)| card.read(cx).model() == model)
        {
            return;
        }
        let (shape, detail_click) = (self.shape, self.detail_click);
        let mut kept: Vec<Entity<TitleCard>> = Vec::with_capacity(models.len());
        for model in models {
            let existing = self.cards.iter().find(|card| card.read(cx).key() == model.key).cloned();
            let card = match existing {
                Some(card) => {
                    card.update(cx, |card, cx| card.set_model(model, cx));
                    card
                }
                None => cx.new(|cx| {
                    let card = TitleCard::new(model, shape, cx).in_rail();
                    if detail_click { card.detail_click() } else { card }
                }),
            };
            // La rangée n'a plus les mêmes cartes : la hauteur de chacune se relève.
            card.read(cx).forget_place();
            kept.push(card);
        }
        self.cards = kept;
        cx.notify();
    }
}

impl Holds for Rail {
    fn parting(&mut self) -> &mut Parting {
        &mut self.hold.parting
    }

    fn held_cards(&self) -> &[Entity<TitleCard>] {
        &self.cards
    }

    /// Le survol commence : la photographie ; il finit : la rangée suit ses données.
    fn hold(&mut self, held: bool, cx: &mut Context<Self>) {
        if held {
            let shown = self.cards.iter().map(|card| card.read(cx).model().clone()).collect();
            self.hold.frozen = Some(shown);
        } else if self.hold.frozen.take().is_some() {
            self.hold.last_seen.clear();
            self.show_held(cx);
        }
    }
}

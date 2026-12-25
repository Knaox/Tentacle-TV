//! Les ENTITÉS de la grille, tenues au pas de la page lue : une carte déjà là (même clé) garde
//! son entité (son image, son survol), les autres naissent ; « Reprendre » reçoit ses cartes.
//!
//! Survolée, la grille ne bouge pas sous le curseur (H-30, la rangée tenue du moteur,
//! `held_row_view`) : le cœur décoché dans Mes favoris, Ma liste retirée, « vu » qui sort un titre
//! de Ma liste — la carte reste à sa place jusqu'au LÂCHER, dans sa dernière version, menu du clic droit compris.
use std::collections::HashMap;

use gpui::{AnyElement, AppContext, Context, Entity, div, prelude::*};
use tentacle_client::{CardModel, held_row_view};
use tentacle_gpui_kit::cards::parting::{self, Holds, Parting};
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};

use super::ListPage;

/// La photographie de la grille le temps du survol, et la dernière version vue de chaque carte.
#[derive(Default)]
pub(super) struct GridHold {
    frozen: Option<Vec<CardModel>>,
    last_seen: HashMap<String, CardModel>,
    /// Partie par le menu du clic droit : la grille tient encore.
    parting: Parting,
}

impl ListPage {
    /// Le corps de la page, qui tient la grille tant que le pointeur est dessus.
    pub(super) fn held_body(&mut self, body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("list-body")
            .on_hover(cx.listener(|page, hovered: &bool, _, cx| parting::hand(page, *hovered, cx)))
            .children(parting::hand_watch(self, cx))
            .child(body)
            .into_any_element()
    }

    /// Les cartes de la liste connue : une carte déjà là (même clé) garde son entité.
    pub(super) fn sync_cards(&mut self, cx: &mut Context<Self>) {
        let Some(found) = self.found.get() else {
            return;
        };
        if found.resume != self.resume_models {
            self.resume_models = found.resume.clone();
            let models = self.resume_models.clone();
            self.resume.update(cx, |rail, cx| rail.set_cards(models, cx));
        }
        let Some(found) = self.found.get().cloned() else {
            return;
        };
        // Un titre parti de la liste n'est plus « retiré d'ici » : il peut y revenir.
        self.removed
            .retain(|target| found.cards.iter().any(|card| &card.list_target_id == target));
        let found = self.arranged(found);
        let held = self.hold.frozen.is_some();
        if held {
            for model in &found.cards {
                self.hold.last_seen.insert(model.key.clone(), model.clone());
            }
        }
        let key = |model: &CardModel| model.key.clone();
        let models = held_row_view(
            &found.cards,
            self.hold.frozen.as_deref(),
            held,
            key,
            &self.hold.last_seen,
        );
        for card in &self.cards {
            let note = self.match_of(card.read(cx).model());
            card.update(cx, |card, cx| card.set_match(note, cx));
        }
        if models.len() == self.cards.len()
            && models
                .iter()
                .zip(&self.cards)
                .all(|(model, card)| card.read(cx).model() == model)
        {
            return;
        }
        let mut kept = Vec::with_capacity(models.len());
        for model in models {
            let existing = self.cards.iter().find(|card| card.read(cx).key() == model.key).cloned();
            kept.push(match existing {
                Some(card) => {
                    card.update(cx, |card, cx| card.set_model(model, cx));
                    card
                }
                None => {
                    let note = self.match_of(&model);
                    let card = cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Grid));
                    card.update(cx, |card, cx| card.set_match(note, cx));
                    card
                }
            });
        }
        self.cards = kept;
    }
}

impl Holds for ListPage {
    fn parting(&mut self) -> &mut Parting {
        &mut self.hold.parting
    }

    fn held_cards(&self) -> &[Entity<TitleCard>] {
        &self.cards
    }

    fn hold(&mut self, held: bool, cx: &mut Context<Self>) {
        if held {
            self.hold.frozen = Some(self.cards.iter().map(|card| card.read(cx).model().clone()).collect());
        } else if self.hold.frozen.take().is_some() {
            self.hold.last_seen.clear();
            self.sync_cards(cx);
            cx.notify();
        }
    }
}

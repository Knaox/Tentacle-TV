//! Les ENTITÉS de la grille, tenues au pas de la page lue : une carte déjà là (même clé) garde
//! son entité (son image, son survol), les autres naissent ; « Reprendre » reçoit ses cartes.
use gpui::{AppContext, Context};
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};

use super::ListPage;

impl ListPage {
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
        let Some(found) = self.found.get() else {
            return;
        };
        if found.cards.len() == self.cards.len()
            && found
                .cards
                .iter()
                .zip(&self.cards)
                .all(|(model, card)| card.read(cx).model() == model)
        {
            return;
        }
        let models = found.cards.clone();
        let mut kept = Vec::with_capacity(models.len());
        for model in models {
            let existing = self.cards.iter().find(|card| card.read(cx).key() == model.key).cloned();
            kept.push(match existing {
                Some(card) => {
                    card.update(cx, |card, cx| card.set_model(model, cx));
                    card
                }
                None => cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Grid)),
            });
        }
        self.cards = kept;
    }
}

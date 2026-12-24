//! LES CARTES d'une réponse, par groupe (films, séries, collections, épisodes) : faites une fois
//! par réponse, jamais à chaque rendu — et la recherche hors bibliothèque relancée avec ce que la
//! bibliothèque montre déjà (`library` d'`ExternalSections`).
use gpui::{Context, Entity, prelude::*};
use tentacle_client::CardModel;
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};

use super::{SearchPage, external};

#[derive(Default)]
pub(super) struct Groups {
    pub(super) movies: Vec<Entity<TitleCard>>,
    pub(super) series: Vec<Entity<TitleCard>>,
    pub(super) collections: Vec<Entity<TitleCard>>,
    pub(super) episodes: Vec<Entity<TitleCard>>,
}

fn cards_of(models: &[CardModel], shape: CardShape, cx: &mut Context<SearchPage>) -> Vec<Entity<TitleCard>> {
    models
        .iter()
        .map(|model| cx.new(|cx| TitleCard::new(model.clone(), shape, cx).caption(CardCaption::Search)))
        .collect()
}

impl SearchPage {
    /// Les cartes de la réponse connue ; rien ne se refait tant qu'elle n'a pas changé.
    pub(super) fn sync_cards(&mut self, cx: &mut Context<Self>) {
        // Une saisie nouvelle se cherche encore : la réponse d'avant reste montrée.
        if self.found.is_loading() && !self.query.is_empty() {
            return;
        }
        let found = self.found.get();
        if found == self.shown.as_ref() {
            return;
        }
        self.shown = found.cloned();
        self.groups = match &self.shown {
            Some(found) => Groups {
                movies: cards_of(&found.movies, CardShape::Poster, cx),
                series: cards_of(&found.series, CardShape::Poster, cx),
                collections: cards_of(&found.collections, CardShape::Poster, cx),
                episodes: cards_of(&found.episodes, CardShape::Landscape, cx),
            },
            None => Groups::default(),
        };
        self.load_gaps(cx);
        // Ce que la bibliothèque a rendu ne se propose pas une seconde fois hors bibliothèque.
        if let Some(found) = &self.shown {
            let mut library = external::twins(&found.movies);
            library.extend(external::twins(&found.series));
            let query = self.query.clone();
            self.external
                .update(cx, |external, cx| external.search(&query, library, cx));
        }
    }

    /// Les séries trouvées à qui il manque des saisons (`SeriesGapsScope`) : UNE question pour la
    /// page ; sans extension qui le sait, rien — et rien ne s'offre.
    pub(super) fn load_gaps(&mut self, cx: &mut Context<Self>) {
        // Les trous connus tiennent jusqu'à la réponse (une relecture ne fait pas clignoter le bouton).
        let Some(found) = &self.shown else {
            self.gaps.clear();
            return;
        };
        let keys: Vec<String> = found
            .series
            .iter()
            .chain(found.top_card.iter())
            .filter_map(|card| crate::titles::seasons::SeasonTarget::of_card(card).map(|target| target.key))
            .collect();
        if keys.is_empty() {
            self.gaps.clear();
            return;
        }
        let client = tentacle_gpui_kit::engine::client(cx);
        let lang = tentacle_gpui_kit::i18n::current_lang().code();
        cx.spawn(async move |page, cx| {
            let gaps = crate::titles::ask::gaps(&client, keys, lang).await;
            let _ = page.update(cx, |page, cx| {
                page.gaps = gaps.into_iter().map(|(key, seasons)| (key, seasons.len())).collect();
                cx.notify();
            });
        })
        .detach();
    }
}

//! Le CHARGEMENT de la grille : la première page de l'état courant, la suivante à l'approche de
//! la fin ; l'état vient de l'adresse, puis de la barre (`bar::BrowseBar`).
use gpui::{Context, Entity, prelude::*};
use tentacle_client::CardPage;
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};
use tentacle_gpui_kit::engine::{self, Loadable, Refused};

use super::LibraryPage;
use crate::ask;

impl LibraryPage {
    /// L'état posé par l'ADRESSE (`?q=…&genres=…`) : le moteur le lit, le champ de recherche le
    /// montre, puis la première page part. Illisible : l'état par défaut.
    pub(super) fn adopt_address(&mut self, query: String, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let window_handle = window.window_handle();
        cx.spawn(async move |page, cx| {
            let parsed = ask::browse_parse(&client, query).await.unwrap_or_default();
            let _ = cx.update_window(window_handle, |_, window, cx| {
                let _ = page.update(cx, |page, cx| {
                    let state = parsed.clone();
                    page.bar.update(cx, |bar, cx| bar.set_state(state, window, cx));
                    page.state = parsed;
                    page.load_first(cx);
                });
            });
        })
        .detach();
    }

    /// La première page de l'état courant : la grille repart de zéro quand elle arrive.
    pub(super) fn load_first(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let (generation, id, state) = (self.generation, self.id.clone(), self.state.clone());
        if self.cards.is_empty() {
            self.first = Loadable::Loading;
        }
        // La page n'a encore rien : la page quittée tient jusqu'à ses titres (`INSTANTANE.md`).
        let first = self.cards.is_empty().then(tentacle_gpui_kit::activity::first_load);
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = ask::library_page_cards(client, id, state, 0).await;
            let _ = page.update(cx, |page, cx| {
                if page.generation == generation {
                    page.take_first(answer, cx);
                }
            });
            // Les titres sont posés : la tenue passe à leurs images.
            drop(first);
        })
        .detach();
    }

    pub(super) fn take_first(&mut self, answer: Result<CardPage, Refused>, cx: &mut Context<Self>) {
        match answer {
            Ok(found) => {
                let platforms = found.platforms;
                self.bar.update(cx, |bar, cx| bar.set_platforms(platforms, cx));
                // Hors bibliothèque : la même recherche, sans ce que la grille montre déjà.
                let (search, library) = (self.state.search.clone(), crate::search::external::twins(&found.cards));
                self.external
                    .update(cx, |external, cx| external.search(&search, library, cx));
                self.cards = found.cards.into_iter().map(|model| Self::card(model, cx)).collect();
                self.next = found.next_page_start;
                self.total = found.total;
                self.first = Loadable::Ready(());
            }
            Err(refused) => self.first = Loadable::Failed(refused),
        }
        self.loading_more = false;
        cx.notify();
    }

    pub(super) fn card(model: tentacle_client::CardModel, cx: &mut Context<Self>) -> Entity<TitleCard> {
        cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Grid))
    }

    /// La page suivante, à l'approche de la fin de la grille.
    pub(super) fn load_more(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.next else { return };
        if self.loading_more {
            return;
        }
        self.loading_more = true;
        let (generation, id, state) = (self.generation, self.id.clone(), self.state.clone());
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = ask::library_page_cards(client, id, state, start).await;
            let _ = page.update(cx, |page, cx| {
                if page.generation != generation {
                    return;
                }
                page.loading_more = false;
                if let Ok(found) = answer {
                    let more: Vec<_> = found.cards.into_iter().map(|model| Self::card(model, cx)).collect();
                    page.cards.extend(more);
                    page.next = found.next_page_start;
                }
                cx.notify();
            });
        })
        .detach();
    }
}

//! Le CHARGEMENT de la grille : la première page de l'état courant, la suivante à l'approche de
//! la fin ; l'état vient de l'adresse, puis de la barre (`bar::BrowseBar`).
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, Context, Entity, prelude::*};
use tentacle_client::{CardModel, CardPage, Client, LibraryBrowseState};
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};
use tentacle_gpui_kit::engine::{self, Loadable, Refused};
use tentacle_gpui_kit::session;

use super::memory::{self, KeptGrid, Reread};
use super::prepare::first_key;
use super::{LibraryPage, head, sort};
use crate::ask;
use crate::deletion::DeletionHost;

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

    /// La grille telle qu'on l'avait laissée dans cet état de la barre, s'il en reste une.
    pub(super) fn remount(&mut self, cx: &mut Context<Self>) {
        if let Some(kept) = memory::take(&self.id, &self.state) {
            self.shown_state = self.state.clone();
            self.show(kept, cx);
        }
    }

    fn show(&mut self, grid: KeptGrid, cx: &mut Context<Self>) {
        // Une page suivante encore en vol était celle de la grille d'avant.
        self.generation += 1;
        self.loading_more = false;
        self.platforms = grid.platforms.clone();
        self.bar.update(cx, |bar, cx| bar.set_platforms(grid.platforms, cx));
        self.account = session::view(cx).map(|view| view.user_id);
        self.cards = self.cards_for(grid.cards, cx);
        self.next = grid.next;
        self.total = grid.total;
        self.first = Loadable::Ready(());
        self.settle(&grid.order, cx);
    }

    /// La page s'en va, ou sa barre change d'état : la grille se garde comme elle est.
    pub(super) fn keep_grid(&self, cx: &App) {
        // Celle du compte d'avant ne passe jamais au suivant.
        let account = session::view(cx).map(|view| view.user_id);
        if !matches!(self.first, Loadable::Ready(())) || self.account != account || self.shelf.head {
            return;
        }
        let grid = KeptGrid {
            cards: self.cards.iter().map(|card| card.read(cx).shared_model()).collect(),
            next: self.next,
            total: self.total,
            order: self.shown_order(cx).unwrap_or_default(),
            platforms: self.platforms.clone(),
        };
        memory::keep(&self.id, &self.shown_state, grid);
    }

    /// La première page de l'état courant : la grille repart de zéro quand elle arrive.
    pub(super) fn load_first(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        // Le moteur ne connaît pas le tri par couleur : il range par titre, l'appareil fait le reste.
        let (generation, id, state) = (self.generation, self.id.clone(), sort::wire(&self.state));
        if self.cards.is_empty() {
            self.first = Loadable::Loading;
        }
        // La page n'a encore rien : elle n'est complète qu'avec ses titres.
        let first = self.cards.is_empty().then(tentacle_gpui_kit::activity::first_load);
        let client = engine::client(cx);
        // À son état d'arrivée, la première page a pu se préparer (le pointeur sur sa ligne).
        let (wanted, asked) = (id.clone(), state.clone());
        let arrival = self.state == sort::arrival(&id, cx);
        let prepared = (arrival && self.cards.is_empty()).then(|| {
            engine::shared(
                cx,
                first_key(&id, &state).read_as("library.first.taken"),
                move |client| ask::library_page_cards(client, wanted, asked, 0),
            )
        });
        // La même barre qu'à l'écran : une relecture, qui ne touche que ce qui a changé.
        let again = self.shown_state == self.state;
        let opening = self.may_open_arranged().then(|| (id.clone(), self.state.clone()));
        cx.spawn(async move |page, cx| {
            let (asking, wanted, asked) = (client.clone(), id.clone(), state.clone());
            let answer = cx.spawn(async move |_| match prepared {
                Some(prepared) => prepared.await,
                None => ask::library_page_cards(asking, wanted, asked, 0).await,
            });
            let order = match opening {
                Some(asked) => head::open(&page, &client, asked, generation, cx).await,
                None => Vec::new(),
            };
            let answer = answer.await;
            if !order.is_empty() {
                drop(first);
                match answer {
                    Ok(found) => {
                        head::complete(&page, &client, (&id, &state), found, (&order, generation), cx).await;
                    }
                    Err(refused) => {
                        let _ = page.update(cx, |page, cx| {
                            if page.generation == generation {
                                page.take_first(Err(refused), again, cx);
                            }
                        });
                    }
                }
                return;
            }
            let mut read_on = None;
            let _ = page.update(cx, |page, cx| {
                if page.generation == generation {
                    read_on = page.take_first(answer, again, cx);
                }
            });
            // Les titres sont posés : la tenue passe à leurs images.
            drop(first);
            if let Some((start, wanted)) = read_on
                && let Ok(whole) = read_until(client, id, state, start, wanted).await
            {
                let _ = page.update(cx, |page, cx| {
                    if page.generation == generation {
                        page.show(whole, cx);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Range la première page. Rend, quand la grille montrée va plus loin et que la bibliothèque a bougé, la
    /// page fraîche et le nombre de titres à relire avant de la remplacer.
    fn take_first(
        &mut self,
        answer: Result<CardPage, Refused>,
        again: bool,
        cx: &mut Context<Self>,
    ) -> Option<(CardPage, usize)> {
        cx.notify();
        let found = match answer {
            Ok(found) => found,
            Err(refused) => {
                // Une relecture qui échoue laisse la grille montrée. Des premières affiches ne sont pas la grille :
                // sans leur suite, le refus se dit, et « Réessayer » la redemande.
                if !again || self.shelf.head || !matches!(self.first, Loadable::Ready(())) {
                    self.first = Loadable::Failed(refused);
                    self.loading_more = false;
                }
                return None;
            }
        };
        // Hors bibliothèque : la même recherche, sans ce que la grille montre déjà.
        let (search, library) = (self.state.search.clone(), crate::search::external::twins(&found.cards));
        self.external
            .update(cx, |external, cx| external.search(&search, library, cx));
        self.shown_state = self.state.clone();
        if again && matches!(self.first, Loadable::Ready(())) && !self.cards.is_empty() {
            let shown: Vec<String> = (self.cards.iter())
                .map(|card| card.read(cx).model().item.id.clone())
                .collect();
            let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
            let fresh: Vec<&str> = found.cards.iter().map(|card| card.item.id.as_str()).collect();
            match memory::reread(&shown, self.total, &fresh, &found) {
                Reread::Same => {
                    for (card, model) in self.cards.iter().zip(found.cards) {
                        card.update(cx, |card, cx| card.set_model(model, cx));
                    }
                    return None;
                }
                Reread::ReadOn => return Some((found, shown.len())),
                Reread::Replace => {}
            }
        }
        self.show(whole(found), cx);
        None
    }

    /// Les cartes de ces titres. Celle qu'on montrait déjà reste la même : la grille se range, elle ne se refait pas.
    fn cards_for(&mut self, models: Vec<Rc<CardModel>>, cx: &mut Context<Self>) -> Vec<Entity<TitleCard>> {
        let cards = std::mem::take(&mut self.cards);
        let mut known: HashMap<String, Entity<TitleCard>> = cards
            .into_iter()
            .map(|card| (card.read(cx).key().to_owned(), card))
            .collect();
        let mut card = |model: Rc<CardModel>| match known.remove(&model.key) {
            Some(card) => {
                card.update(cx, |card, cx| card.set_model(model, cx));
                card
            }
            None => Self::card(model, cx),
        };
        models.into_iter().map(&mut card).collect()
    }

    pub(super) fn card(model: impl Into<Rc<CardModel>>, cx: &mut Context<Self>) -> Entity<TitleCard> {
        cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Grid))
    }

    /// La page suivante, à l'approche de la fin de la grille.
    pub(super) fn load_more(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.next else { return };
        if self.loading_more {
            return;
        }
        self.loading_more = true;
        let (generation, id, state) = (self.generation, self.id.clone(), sort::wire(&self.state));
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
                    page.arrange(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn whole(page: CardPage) -> KeptGrid {
    KeptGrid {
        order: Vec::new(),
        cards: page.cards.into_iter().map(Rc::new).collect(),
        next: page.next_page_start,
        total: page.total,
        platforms: page.platforms,
    }
}

/// Relit la suite de `first` jusqu'à `wanted` titres (jusqu'où l'on avait défilé).
async fn read_until(
    client: Client,
    id: String,
    state: LibraryBrowseState,
    first: CardPage,
    wanted: usize,
) -> Result<KeptGrid, Refused> {
    let mut grid = whole(first);
    while let Some(start) = grid.next.filter(|_| grid.cards.len() < wanted) {
        let page = ask::library_page_cards(client.clone(), id.clone(), state.clone(), start).await?;
        grid.cards.extend(page.cards.into_iter().map(Rc::new));
        grid.next = page.next_page_start;
    }
    Ok(grid)
}

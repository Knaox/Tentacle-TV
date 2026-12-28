//! L'OUVERTURE d'une bibliothèque déjà rangée par couleur, même après un redémarrage de l'app : ses premières affiches se
//! posent dans l'ordre où on l'avait laissée (`wall::kept`, au moteur), et le reste se lit derrière avant de les rejoindre.
//! Sans cela, la première page arrivait par ordre alphabétique et tout se rangeait à nouveau, à chaque lancement.
use std::collections::HashMap;

use gpui::{App, AsyncApp, Context, Entity, WeakEntity};
use tentacle_client::{CardModel, CardPage, Client, LibraryBrowseState};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::session;

use super::rest::{bear, pages_from};
use super::{LibraryPage, sort};
use crate::ask;

/// Les affiches de l'ouverture : deux écrans d'un grand moniteur.
const HEAD: usize = 90;

impl LibraryPage {
    /// Cette grille s'ouvre-t-elle peut-être dans un ordre déjà connu ?
    pub(super) fn may_open_arranged(&self) -> bool {
        self.cards.is_empty() && sort::by_color(&self.state) && !self.narrowed()
    }

    /// Les premières affiches de l'ordre gardé, en attendant la bibliothèque entière.
    fn show_head(&mut self, head: Vec<CardModel>, order: &[String], cx: &mut Context<Self>) {
        self.shown_state = self.state.clone();
        self.account = session::view(cx).map(|view| view.user_id);
        self.cards = head.into_iter().map(|model| Self::card(model, cx)).collect();
        // Il en reste : ni durée totale, ni page suivante à demander, tant que tout n'est pas lu.
        (self.next, self.loading_more, self.shelf.head) = (Some(0), true, true);
        self.total = i64::try_from(order.len()).unwrap_or(i64::MAX);
        self.first = Loadable::Ready(());
        self.lay_as_left(order, cx);
    }

    /// La bibliothèque entière rejoint ses premières affiches : celles qu'on montrait restent les mêmes.
    fn join_head(
        &mut self,
        first: CardPage,
        (born, next): (Vec<Entity<TitleCard>>, Option<i64>),
        order: &[String],
        cx: &mut Context<Self>,
    ) {
        let shown: HashMap<String, Entity<TitleCard>> = (std::mem::take(&mut self.cards).into_iter())
            .map(|card| (card.read(cx).key().to_owned(), card))
            .collect();
        let known = |fresh: Entity<TitleCard>, cx: &mut Context<Self>| {
            let Some(card) = shown.get(fresh.read(cx).key()).cloned() else {
                return fresh;
            };
            let model = fresh.read(cx).shared_model();
            card.update(cx, |card, cx| card.set_model(model, cx));
            card
        };
        self.cards = born.into_iter().map(|card| known(card, cx)).collect();
        (self.next, self.total) = (next, first.total);
        self.platforms = first.platforms.clone();
        self.bar.update(cx, |bar, cx| bar.set_platforms(first.platforms, cx));
        // Sous la main, rien ne bouge : l'ordre d'hier, et ce qui a changé attend qu'elle s'en aille.
        let held = self.shelf.held;
        self.settle(if held { order } else { &[] }, cx);
        self.shelf.stale |= held;
        cx.notify();
    }

    /// Tout est rangé et rien ne manque : cet ordre se retrouvera à l'ouverture suivante.
    pub(super) fn keep_shown_order(&self, ids: Vec<String>, cx: &App) {
        if !self.narrowed() && self.shown_state == self.state {
            let (client, id, state) = (engine::client(cx), self.id.clone(), self.shown_state.clone());
            cx.spawn(async move |_| ask::keep_order(client, id, state, ids).await)
                .detach();
        }
    }
}

/// Pose les premières affiches d'un ordre gardé. Rend cet ordre ; vide : rien ne s'est posé.
pub(super) async fn open(
    page: &WeakEntity<LibraryPage>,
    client: &Client,
    (id, state): (String, LibraryBrowseState),
    generation: u64,
    cx: &mut AsyncApp,
) -> Vec<String> {
    let order = ask::kept_order(client, id, state).await;
    if order.is_empty() {
        return order;
    }
    let ids = order.iter().take(HEAD).cloned().collect();
    let Ok(head) = ask::grid_cards(client.clone(), ids).await else {
        return Vec::new();
    };
    let shown = page.update(cx, |page, cx| {
        let still = page.generation == generation && page.cards.is_empty() && !head.is_empty();
        if still {
            page.show_head(head, &order, cx);
        }
        still
    });
    if shown.unwrap_or(false) { order } else { Vec::new() }
}

/// Lit la bibliothèque entière derrière ses premières affiches, puis les réunit.
pub(super) async fn complete(
    page: &WeakEntity<LibraryPage>,
    client: &Client,
    (id, state): (&str, &LibraryBrowseState),
    mut first: CardPage,
    (order, generation): (&[String], u64),
    cx: &mut AsyncApp,
) {
    let mut models = std::mem::take(&mut first.cards);
    let mut next = first.next_page_start;
    if let Some(start) = next {
        let (more, left) = pages_from(client, (id, state), start, first.total, cx).await;
        models.extend(more);
        next = left;
    }
    let Some(born) = bear(page, models, cx).await else {
        return;
    };
    let _ = page.update(cx, |page, cx| {
        if page.generation == generation {
            page.join_head(first, (born, next), order, cx);
        }
    });
}

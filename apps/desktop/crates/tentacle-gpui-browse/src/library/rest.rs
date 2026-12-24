//! LA SUITE d'une bibliothèque rangée par couleur : la couleur se range en entier, pas page après page.
use std::time::Duration;

use gpui::Context;
use tentacle_client::CardModel;
use tentacle_gpui_kit::engine::{self, Loadable};

use super::{LibraryPage, sort};
use crate::ask;

/// Les pages lues ensemble pour finir la bibliothèque.
const TOGETHER: usize = 3;
/// Les cartes créées d'un coup.
const BORN_TOGETHER: usize = 40;
/// La taille d'une page du moteur (`catalog_filters`).
const PAGE: i64 = 50;

impl LibraryPage {
    /// La couleur range la bibliothèque ENTIÈRE : le reste de ses pages, trois à la fois, posées d'un coup.
    pub(super) fn read_rest(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.next else { return };
        self.loading_more = true;
        let (generation, id, state) = (self.generation, self.id.clone(), sort::wire(&self.shown_state));
        let (client, total) = (engine::client(cx), self.total);
        // Les tons de la première page n'attendent pas la dernière.
        self.read_tones(cx);
        self.shelf.rest = Some(cx.spawn(async move |page, cx| {
            let mut more: Vec<CardModel> = Vec::new();
            let mut next = Some(start);
            let starts: Vec<i64> = (0..).map(|k| start + k * PAGE).take_while(|at| *at < total).collect();
            'reading: for lot in starts.chunks(TOGETHER) {
                let asked: Vec<_> = lot
                    .iter()
                    .map(|at| {
                        let (client, id, state, at) = (client.clone(), id.clone(), state.clone(), *at);
                        cx.spawn(async move |_| ask::library_page_cards(client, id, state, at).await)
                    })
                    .collect();
                for (one, at) in asked.into_iter().zip(lot) {
                    // Une page qui manque : la grille s'arrête là, sa suite se demandera en défilant.
                    let Ok(found) = one.await else {
                        next = Some(*at);
                        break 'reading;
                    };
                    next = found.next_page_start;
                    more.extend(found.cards);
                }
            }
            // Mille cartes naissent par petits paquets : aucune image ne les attend toutes.
            let mut born = Vec::with_capacity(more.len());
            let mut more = more.into_iter().peekable();
            while more.peek().is_some() {
                let lot: Vec<CardModel> = more.by_ref().take(BORN_TOGETHER).collect();
                let Ok(lot) = page.update(cx, |_, cx| {
                    lot.into_iter().map(|model| Self::card(model, cx)).collect::<Vec<_>>()
                }) else {
                    return;
                };
                born.extend(lot);
                cx.background_executor().timer(Duration::from_millis(4)).await;
            }
            let _ = page.update(cx, |page, cx| {
                if page.generation != generation || !matches!(page.first, Loadable::Ready(())) {
                    return;
                }
                page.loading_more = false;
                page.next = next;
                page.cards.extend(born);
                if page.shelf.held {
                    // Sous la main : la suite se pose après ce qu'on regarde, le rangement attend.
                    let shown = page.shelf.shown.len();
                    let tail = page.cards.iter().skip(shown).cloned().collect::<Vec<_>>();
                    page.shelf.shown.extend(tail);
                    page.shelf.stale = true;
                } else {
                    page.arrange(cx);
                }
                page.read_tones(cx);
                cx.notify();
            });
        }));
    }
}

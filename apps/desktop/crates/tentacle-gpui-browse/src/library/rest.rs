//! LA SUITE d'une bibliothèque rangée par couleur : la couleur se range en entier, pas page après page.
use std::time::Duration;

use gpui::{AsyncApp, Context, Entity, WeakEntity};
use tentacle_client::{CardModel, Client, LibraryBrowseState};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::engine::{self, Loadable};

use super::{LibraryPage, sort};
use crate::ask;

/// Les pages lues ensemble pour finir la bibliothèque.
const TOGETHER: usize = 3;
/// Les cartes créées d'un coup.
const BORN_TOGETHER: usize = 40;
/// La taille d'une page du moteur (`catalog_filters`).
const PAGE: i64 = 50;

/// Les pages d'une bibliothèque à partir de `start`, trois à la fois, et où reprendre si l'une d'elles manque.
pub(super) async fn pages_from(
    client: &Client,
    (id, state): (&str, &LibraryBrowseState),
    start: i64,
    total: i64,
    cx: &mut AsyncApp,
) -> (Vec<CardModel>, Option<i64>) {
    let mut more: Vec<CardModel> = Vec::new();
    let mut next = Some(start);
    let starts: Vec<i64> = (0..).map(|k| start + k * PAGE).take_while(|at| *at < total).collect();
    for lot in starts.chunks(TOGETHER) {
        let asked: Vec<_> = lot
            .iter()
            .map(|at| {
                let (client, id, state, at) = (client.clone(), id.to_owned(), state.clone(), *at);
                cx.spawn(async move |_| ask::library_page_cards(client, id, state, at).await)
            })
            .collect();
        for (one, at) in asked.into_iter().zip(lot) {
            // Une page qui manque : la grille s'arrête là, sa suite se demandera en défilant.
            let Ok(found) = one.await else {
                return (more, Some(*at));
            };
            next = found.next_page_start;
            more.extend(found.cards);
        }
    }
    (more, next)
}

/// Mille cartes naissent par petits paquets : aucune image ne les attend toutes. `None` : la page est partie.
pub(super) async fn bear(
    page: &WeakEntity<LibraryPage>,
    models: Vec<CardModel>,
    cx: &mut AsyncApp,
) -> Option<Vec<Entity<TitleCard>>> {
    let mut born = Vec::with_capacity(models.len());
    let mut models = models.into_iter().peekable();
    while models.peek().is_some() {
        let lot: Vec<CardModel> = models.by_ref().take(BORN_TOGETHER).collect();
        let lot = page.update(cx, |_, cx| {
            lot.into_iter()
                .map(|model| LibraryPage::card(model, cx))
                .collect::<Vec<_>>()
        });
        born.extend(lot.ok()?);
        cx.background_executor().timer(Duration::from_millis(4)).await;
    }
    Some(born)
}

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
            let (more, next) = pages_from(&client, (&id, &state), start, total, cx).await;
            let Some(born) = bear(&page, more, cx).await else {
                return;
            };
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

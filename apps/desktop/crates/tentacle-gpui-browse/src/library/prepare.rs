//! PRÉPARER une bibliothèque qu'on vise (`route::prepare`) : son en-tête et la première page de sa grille,
//! demandés sous les clés que la page relira, puis les affiches de son premier écran — sans elles, la page
//! prête attendait encore un aller-retour. Une bibliothèque déjà vue a sa grille gardée (`memory.rs`) : elle se
//! montre d'elle-même, rien ne part d'avance.
use gpui::{App, Pixels, Size, Window, px, size};
use tentacle_client::{CardModel, CardPage, LibraryBrowseState};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::{images, page, rail};

use super::{BANNER_FRESH, FRESH, GRID_GUTTER, above_grid, grid, memory};
use crate::ask;

pub(super) fn libraries_key() -> QueryKey {
    QueryKey::new("libraries", &())
}

pub(super) fn key(name: &'static str, id: &str) -> QueryKey {
    QueryKey::new(name, &id.to_owned())
}

/// La première page de la grille, la barre à son état d'office : la seule qui se prépare.
pub(super) fn first_key(id: &str) -> QueryKey {
    key("library.first", id)
}

/// Les affiches du premier écran : leur taille, leur nombre.
struct FirstScreen {
    poster: Size<Pixels>,
    count: usize,
    scale: f32,
}

impl FirstScreen {
    fn of(window: &Window) -> Self {
        let width = f32::from(rail::page_width(window)) - 2.0 * GRID_GUTTER;
        let columns = grid::columns(width, f32::from(page::width(window)));
        let card = grid::card_width(width, columns);
        let view = f32::from(window.viewport_size().height) - above_grid(window);
        let rows = (view / grid::row_stride(card)).ceil().max(1.0) as usize;
        Self {
            poster: size(px(card), px(card * 1.5)),
            count: columns * rows,
            scale: window.scale_factor(),
        }
    }

    fn warm(&self, page: &CardPage, cx: &mut App) {
        let posters = page.cards.iter().take(self.count);
        for url in posters.filter_map(|card| card.poster_url.as_deref()) {
            images::warm_at(url, self.poster, self.scale, cx);
        }
    }
}

/// Son fond et son halo : la bannière mesure sa place avant de les décoder, leurs octets suffisent.
fn warm_banner(card: Option<&CardModel>, cx: &App) {
    let urls = card.map(|card| [card.banner_url.clone(), card.banner_halo_url.clone()]);
    for url in urls.into_iter().flatten().flatten() {
        images::fetch_ahead(url, cx);
    }
}

/// Demande ce que la page `/library/<id>` demandera en naissant.
pub(crate) fn prepare(id: &str, cx: &mut App) {
    let state = LibraryBrowseState::default();
    if memory::recall(id, &state).is_some() {
        return;
    }
    let ids: [String; 4] = std::array::from_fn(|_| id.to_owned());
    let [counts, genres, banner, first] = ids;
    engine::prefetch(cx, libraries_key(), FRESH, ask::libraries);
    crate::deletion::prepare(id, cx);
    let window = cx.windows().first().copied();
    let screen = window.and_then(|window| window.update(cx, |_, window, _| FirstScreen::of(window)).ok());
    engine::prefetch_then(
        cx,
        first_key(id),
        FRESH,
        move |client| ask::library_page_cards(client, first, state, 0),
        move |page: &CardPage, cx| {
            if let Some(screen) = screen {
                screen.warm(page, cx);
            }
        },
    );
    engine::prefetch(cx, key("library.counts", id), FRESH, move |client| {
        ask::library_header_counts(client, counts)
    });
    engine::prefetch(cx, key("library.genres", id), FRESH, move |client| {
        ask::library_genres(client, genres)
    });
    engine::prefetch_then(
        cx,
        key("library.banner", id),
        BANNER_FRESH,
        move |client| ask::library_banner(client, banner),
        |card: &Option<CardModel>, cx| warm_banner(card.as_ref(), cx),
    );
}

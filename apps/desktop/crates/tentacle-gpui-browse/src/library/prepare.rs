//! PRÉPARER une bibliothèque qu'on vise (`route::prepare`) : son en-tête et la première page de sa grille,
//! demandés sous les clés que la page relira, puis les affiches de son premier écran — sans elles, la page
//! prête attendait encore un aller-retour. Une bibliothèque déjà vue a sa grille gardée (`memory.rs`) : elle se
//! montre d'elle-même, rien ne part d'avance.
use gpui::{App, Pixels, Size, Window, px, size};
use tentacle_client::{CardPage, LibraryBrowseState};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::{images, page};

use super::{FRESH, grid, heading, memory, sort};
use crate::ask;

pub(super) fn libraries_key() -> QueryKey {
    QueryKey::new("libraries", &())
}

pub(super) fn key(name: &'static str, id: &str) -> QueryKey {
    QueryKey::new(name, &id.to_owned())
}

/// La première page de la grille dans cet état : seule celle de l'arrivée se prépare.
pub(super) fn first_key(id: &str, state: &LibraryBrowseState) -> QueryKey {
    QueryKey::new("library.first", &(id, &state.sort_by, &state.sort_order))
}

/// Ce qui précède la grille à l'arrivée, avant qu'elle soit posée : la tête, la barre, le spectre.
pub(super) fn above_grid(window: &Window) -> f32 {
    f32::from(page::TOP) + heading::height(window) + 28.0 + 36.0 + 136.0
}

/// Les affiches du premier écran : leur taille, leur nombre.
struct FirstScreen {
    poster: Size<Pixels>,
    count: usize,
    scale: f32,
}

impl FirstScreen {
    fn of(window: &Window) -> Self {
        let width = heading::content_width(window);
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

/// Demande ce que la page `/library/<id>` demandera en naissant.
pub(crate) fn prepare(id: &str, cx: &mut App) {
    let state = sort::arrival(id, cx);
    if memory::recall(id, &state).is_some() {
        return;
    }
    let ids: [String; 3] = std::array::from_fn(|_| id.to_owned());
    let [counts, genres, first] = ids;
    engine::prefetch(cx, libraries_key(), FRESH, ask::libraries);
    crate::deletion::prepare(id, cx);
    let window = cx.windows().first().copied();
    let screen = window.and_then(|window| window.update(cx, |_, window, _| FirstScreen::of(window)).ok());
    engine::prefetch_then(
        cx,
        first_key(id, &sort::wire(&state)),
        FRESH,
        move |client| ask::library_page_cards(client, first, sort::wire(&state), 0),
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
}

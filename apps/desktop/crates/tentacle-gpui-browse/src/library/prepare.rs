//! PRÉPARER une bibliothèque qu'on vise (`route::prepare`) : son en-tête et la première page de sa grille,
//! demandés sous les clés que la page relira. Une bibliothèque déjà vue a sa grille gardée (`memory.rs`) : elle
//! se montre d'elle-même, rien ne part d'avance.
use gpui::App;
use tentacle_client::LibraryBrowseState;
use tentacle_gpui_kit::engine::{self, QueryKey};

use super::{BANNER_FRESH, FRESH, memory};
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

/// Demande ce que la page `/library/<id>` demandera en naissant.
pub(crate) fn prepare(id: &str, cx: &mut App) {
    let state = LibraryBrowseState::default();
    if memory::recall(id, &state).is_some() {
        return;
    }
    let ids: [String; 4] = std::array::from_fn(|_| id.to_owned());
    let [counts, genres, banner, first] = ids;
    engine::prefetch(cx, libraries_key(), FRESH, ask::libraries);
    engine::prefetch(cx, first_key(id), FRESH, move |client| {
        ask::library_page_cards(client, first, state, 0)
    });
    engine::prefetch(cx, key("library.counts", id), FRESH, move |client| {
        ask::library_header_counts(client, counts)
    });
    engine::prefetch(cx, key("library.genres", id), FRESH, move |client| {
        ask::library_genres(client, genres)
    });
    engine::prefetch(cx, key("library.banner", id), BANNER_FRESH, move |client| {
        ask::library_banner(client, banner)
    });
}

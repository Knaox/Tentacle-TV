//! Ce que la grille GARDE d'une visite à l'autre : ses titres, jusqu'où on l'avait défilée. Une bibliothèque
//! déjà vue se remontre dans l'image du clic, à sa hauteur ; ses titres se relisent derrière.
//!
//! Quatre grilles au plus (celles d'un aller-retour entre bibliothèques), une par état de la barre — les
//! réponses du moteur, pas les images. Oubliées avec le compte, comme toute réponse gardée.
use std::collections::VecDeque;

use tentacle_client::{CardModel, CardPage, LibraryBrowseState, PlatformOption};
use tentacle_gpui_kit::engine::{self, QueryKey};

const MOST: usize = 4;

#[derive(Clone)]
pub(super) struct KeptGrid {
    pub cards: Vec<CardModel>,
    pub next: Option<i64>,
    pub total: i64,
    /// L'ordre de l'écran (la couleur range ici) : au retour d'une fiche, l'affiche quittée est où on l'a laissée,
    /// même si des couleurs sont arrivées entre-temps.
    pub order: Vec<String>,
    /// Ce que propose le menu « Plateformes » de la barre.
    pub platforms: Vec<PlatformOption>,
}

type Shelf = VecDeque<((String, LibraryBrowseState), KeptGrid)>;

fn key() -> QueryKey {
    QueryKey::new("library.grids", &())
}

/// La grille laissée dans cet état de la barre.
pub(super) fn recall(id: &str, state: &LibraryBrowseState) -> Option<KeptGrid> {
    let shelf: Shelf = engine::recall(&key())?;
    let mut shelf = shelf.into_iter();
    shelf
        .find(|((known, at), _)| known == id && at == state)
        .map(|(_, grid)| grid)
}

/// Garde la grille telle qu'on la quitte ; une grille vide ne se garde pas.
pub(super) fn keep(id: &str, state: &LibraryBrowseState, grid: KeptGrid) {
    if grid.cards.is_empty() {
        return;
    }
    let mut shelf: Shelf = engine::recall(&key()).unwrap_or_default();
    shelf.retain(|((known, at), _)| !(known == id && at == state));
    shelf.push_front(((id.to_owned(), state.clone()), grid));
    shelf.truncate(MOST);
    engine::keep(&key(), shelf);
}

/// Ce que la relecture de la PREMIÈRE page dit d'une grille déjà montrée. PUR, testé.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Reread {
    /// Les mêmes titres, dans le même ordre : leurs marqueurs (vu, reprise) se mettent à jour sur place.
    Same,
    /// La bibliothèque a bougé et la grille tenait en une page : la nouvelle la remplace.
    Replace,
    /// Elle a bougé, et l'on a défilé plus loin : les pages suivantes se relisent avant de la remplacer —
    /// jamais une grille qui raccourcit sous les yeux.
    ReadOn,
}

pub(super) fn reread(shown: &[&str], total: i64, fresh: &[&str], page: &CardPage) -> Reread {
    verdict(shown, total, fresh, page.total, page.next_page_start.is_some())
}

fn verdict(shown: &[&str], total: i64, fresh: &[&str], fresh_total: i64, more: bool) -> Reread {
    if shown.starts_with(fresh) && fresh_total == total {
        Reread::Same
    } else if shown.len() > fresh.len() && more {
        Reread::ReadOn
    } else {
        Reread::Replace
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_scrolled_far_never_shrinks_under_the_eyes() {
        let shown = ["a", "b", "c", "d"];
        assert_eq!(verdict(&shown, 4, &["a", "b"], 4, true), Reread::Same);
        // Un ajout en tête : on relit jusqu'où l'on était.
        assert_eq!(verdict(&shown, 4, &["z", "a"], 5, true), Reread::ReadOn);
        // Un titre de moins, plus loin que la première page : le total le dit.
        assert_eq!(verdict(&shown, 4, &["a", "b"], 3, true), Reread::ReadOn);
        assert_eq!(verdict(&["a", "b"], 2, &["b", "a"], 2, false), Reread::Replace);
    }
}

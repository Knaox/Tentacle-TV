//! Ce que la grille GARDE d'une visite à l'autre : ses titres, jusqu'où on l'avait défilée. Une bibliothèque
//! déjà vue se remontre dans l'image du clic, à sa hauteur ; ses titres se relisent derrière.
//!
//! Quatre grilles au plus (celles d'un aller-retour entre bibliothèques), une par état de la barre — les
//! réponses du moteur, pas les images. Oubliées avec le compte, comme toute réponse gardée.
//!
//! La couleur range une bibliothèque ENTIÈRE : une grille gardée peut compter des milliers de titres, à cinq kilo-octets
//! et plus chacun. Au-delà de `MOST_TITLES` en tout, les plus anciennes partent ; la dernière quittée reste toujours.
use std::collections::VecDeque;
use std::rc::Rc;

use tentacle_client::{CardModel, CardPage, LibraryBrowseState, PlatformOption};
use tentacle_gpui_kit::engine::{self, QueryKey};

const MOST: usize = 4;
const MOST_TITLES: usize = 3_000;

#[derive(Clone)]
pub(super) struct KeptGrid {
    /// Les titres des cartes elles-mêmes : garder une grille ne copie que des adresses.
    pub cards: Vec<Rc<CardModel>>,
    pub next: Option<i64>,
    pub total: i64,
    /// L'ordre de l'écran (la couleur range ici) : au retour d'une fiche, l'affiche quittée est où on l'a laissée,
    /// même si des couleurs sont arrivées entre-temps.
    pub order: Vec<String>,
    /// Ce que propose le menu « Plateformes » de la barre.
    pub platforms: Vec<PlatformOption>,
}

/// Partagées : relire l'étagère ne copie pas ses grilles.
type Shelf = VecDeque<((String, LibraryBrowseState), Rc<KeptGrid>)>;

/// Combien de grilles garder, de la plus récente à la plus ancienne, d'après leur nombre de titres. PUR.
fn kept(titles: impl IntoIterator<Item = usize>) -> usize {
    let mut room = MOST_TITLES;
    let fits = titles.into_iter().take(MOST).enumerate().take_while(|(rank, count)| {
        let fits = *rank == 0 || *count <= room;
        room = room.saturating_sub(*count);
        fits
    });
    fits.count()
}

fn key() -> QueryKey {
    QueryKey::new("library.grids", &())
}

/// La grille laissée dans cet état de la barre, REPRISE : la page qui la montre la remettra en partant. Laissée là, ses
/// titres vivaient deux fois tant que la page était ouverte, et une copie de milliers de titres coûtait une image.
pub(super) fn take(id: &str, state: &LibraryBrowseState) -> Option<KeptGrid> {
    let mut shelf: Shelf = engine::recall(&key())?;
    let at = shelf.iter().position(|((known, at), _)| known == id && at == state)?;
    let (_, grid) = shelf.remove(at)?;
    // L'étagère d'avant s'en va avec cette écriture : la grille n'est plus qu'à nous, rien ne se copie.
    engine::keep(&key(), shelf);
    Some(Rc::unwrap_or_clone(grid))
}

/// Une grille est-elle gardée pour cet état ? Sans rien copier.
pub(super) fn knows(id: &str, state: &LibraryBrowseState) -> bool {
    let shelf: Option<Shelf> = engine::recall(&key());
    (shelf.iter().flatten()).any(|((known, at), _)| known == id && at == state)
}

/// Garde la grille telle qu'on la quitte ; une grille vide ne se garde pas.
pub(super) fn keep(id: &str, state: &LibraryBrowseState, grid: KeptGrid) {
    if grid.cards.is_empty() {
        return;
    }
    let mut shelf: Shelf = engine::recall(&key()).unwrap_or_default();
    shelf.retain(|((known, at), _)| !(known == id && at == state));
    shelf.push_front(((id.to_owned(), state.clone()), Rc::new(grid)));
    let kept = kept(shelf.iter().map(|(_, grid)| grid.cards.len()));
    shelf.truncate(kept);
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
    fn a_grid_is_taken_back_once_and_left_again() {
        let state = LibraryBrowseState::default();
        let card = crate::home::scene::card_for_tests("a", "Movie", 0);
        let grid = KeptGrid {
            cards: vec![Rc::new(card)],
            next: None,
            total: 1,
            order: vec!["a".to_owned()],
            platforms: Vec::new(),
        };
        keep("films", &state, grid);
        assert!(knows("films", &state) && !knows("séries", &state));
        let back = take("films", &state).expect("la grille quittée");
        assert_eq!((back.cards.len(), back.total), (1, 1));
        assert!(
            !knows("films", &state) && take("films", &state).is_none(),
            "la page la tient"
        );
        keep("films", &state, back);
        assert!(knows("films", &state), "elle la remet en partant");
    }

    #[test]
    fn the_grids_we_left_stay_within_bounds() {
        assert_eq!(kept([120, 40, 300, 80, 60]), 4, "quatre grilles ordinaires");
        // Une bibliothèque de cinq mille titres se garde, seule.
        assert_eq!(kept([5_000, 40]), 1);
        assert_eq!(kept([40, 5_000, 40]), 1);
        assert_eq!(kept([1_000, 1_500, 500, 1]), 3);
        assert_eq!(kept([]), 0);
    }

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

//! ⌘K À LA PAGE : une page qui a SA recherche la réclame (`SearchField::claims_hotkey`), et ⌘K y
//! place le curseur, texte choisi, au lieu d'ouvrir la recherche globale — comme le hub d'une extension dans
//! CEF (`useSearchHotkey` : « ⌘K / Ctrl+K place le curseur dans la barre de recherche de la page
//! courante »). Sans réclamation pour l'adresse affichée, la recherche globale, comme avant.
//!
//! La réclamation est posée à chaque rendu du champ, avec l'adresse de la page : elle ne vaut que
//! pour cette adresse, et tant que le champ existe (référence faible).
use gpui::{App, Entity, Global, WeakEntity, Window};
use gpui_base::input::InputState;

use crate::route;

/// Le champ qui réclame ⌘K, et l'adresse de la page qui l'affiche.
struct PageSearch {
    field: WeakEntity<InputState>,
    path: String,
}

impl Global for PageSearch {}

/// Le champ réclame ⌘K pour la page affichée (posé à chaque rendu ; le dernier rendu l'emporte).
pub(super) fn claim(state: &Entity<InputState>, cx: &mut App) {
    let path = route::current(cx).path;
    let same = cx
        .try_global::<PageSearch>()
        .is_some_and(|claim| claim.path == path && claim.field.entity_id() == state.entity_id());
    if !same {
        cx.set_global(PageSearch {
            field: state.downgrade(),
            path,
        });
    }
}

/// ⌘K : la recherche que la page affichée réclame reçoit le curseur, son texte choisi. `false` : aucune
/// (la recherche globale s'ouvre).
pub fn focus_page_search(window: &mut Window, cx: &mut App) -> bool {
    let path = route::current(cx).path;
    let Some(field) = cx
        .try_global::<PageSearch>()
        .filter(|claim| claim.path == path)
        .and_then(|claim| claim.field.upgrade())
    else {
        return false;
    };
    field.update(cx, |field, cx| {
        field.focus(window, cx);
        field.select_all(window, cx);
    });
    true
}

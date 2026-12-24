//! LA PAGE SE POUSSE : la colonne s'ouvre ou se replie, la page prend tout de suite sa nouvelle largeur, et GLISSE à sa
//! place avec le bord de la colonne. Une image qui passe SOUS la colonne, elle, ne bouge pas : elle se pose dans
//! `behind`, qui la retient d'autant.
use std::cell::Cell;

use gpui::{App, IntoElement, Window};

use super::mover::{self, Go, Mover, mover};
use super::spring::SLIDE;
use crate::route;

thread_local! {
    /// La visite dont la page retient son image.
    static HOLDS: Cell<u64> = const { Cell::new(0) };
}

fn page_key() -> u64 {
    mover::key("aside.page")
}

fn behind_key() -> u64 {
    mover::key("aside.behind")
}

/// La page, dans son calque (la coquille seule l'appelle).
pub fn page(child: impl IntoElement) -> Mover {
    mover(page_key(), child)
}

/// L'image d'une page qui va bord à bord (`page::claim_bleed`), avec ses voiles : elle reste où elle est.
pub fn behind(child: impl IntoElement, cx: &App) -> Mover {
    HOLDS.set(route::visit_id(cx));
    mover(behind_key(), child)
}

/// Le bord gauche du contenu était `from` points plus à droite (négatif : plus à gauche) : la page en part.
pub fn shift(from: f32, bleeds: bool, window: &mut Window, cx: &mut App) {
    let held = HOLDS.get() == route::visit_id(cx);
    // Bord à bord sans image retenue : la pousser découvrirait la fenêtre.
    if cx.reduce_motion() || (bleeds && !held) {
        return;
    }
    mover::resettle(page_key(), (from, 0.0), Go::with(SLIDE).glassy(), window, cx);
    if bleeds {
        mover::resettle(behind_key(), (-from, 0.0), Go::with(SLIDE).glassy(), window, cx);
    }
}

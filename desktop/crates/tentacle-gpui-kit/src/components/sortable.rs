//! LA LISTE RÉORDONNABLE au glisser-déposer — celle de `HomeRowsEditor.tsx` (glisser-déposer HTML5
//! natif) : toute la rangée se prend, celle qu'on tient s'estompe (`opacity-50`), celle qu'on survole
//! prend l'accent (`bg-accent-soft`, liseré d'accent de 1,5), et au lâcher la rangée prise va À LA
//! PLACE de celle où on la pose (`moveRow`). Ce qui suit le pointeur est la rangée elle-même, en
//! plus léger — l'image de glisser du navigateur.
//!
//! ```ignore
//! let row = div().id(("home-row", index)).…;                 // la rangée, telle qu'elle se dessine
//! let row = sortable::row(row, Sortable::new("home-rows", index, label), move |from, to, _, cx| {
//!     page.update(cx, |page, cx| page.move_row(from, to, cx)).ok();
//! }, cx);
//! ```
//!
//! La rangée garde ses boutons (monter, descendre, interrupteur) : un clic sans déplacement reste un
//! clic. Les flèches restent le chemin du clavier.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Context, Div, Global, IntoElement, Pixels, Render, SharedString, Stateful, Window, canvas, div, prelude::*, px,
};

use crate::icons::{Icon, icon};
use crate::theme;

/// L'épaisseur du liseré d'une cible (`shadow-[inset_0_0_0_1.5px_var(--accent)]`).
pub const RING: f32 = 1.5;
/// L'opacité de la rangée prise (`opacity-50`) et de ce qui suit le pointeur.
const HELD_OPACITY: f32 = 0.5;
const GHOST_OPACITY: f32 = 0.85;

/// Une rangée d'une liste réordonnable : sa liste, son rang, son libellé.
#[derive(Clone)]
pub struct Sortable {
    pub list: SharedString,
    pub index: usize,
    label: SharedString,
    /// La largeur de la rangée, relevée à sa peinture (ce qui suit le pointeur la reprend).
    width: Rc<Cell<Pixels>>,
}

impl Sortable {
    pub fn new(list: impl Into<SharedString>, index: usize, label: impl Into<SharedString>) -> Self {
        Self {
            list: list.into(),
            index,
            label: label.into(),
            width: Rc::default(),
        }
    }
}

/// Ce qui suit le pointeur : la rangée, en plus léger.
struct Ghost(Sortable);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .w(self.0.width.get().max(px(160.0)))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.surface_2)
            .shadow(theme::shadow_dropdown())
            .px(px(12.0))
            .py(px(6.0))
            .opacity(GHOST_OPACITY)
            .child(icon(Icon::DotsSixVertical, px(16.0), p.text_quaternary))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(14.0))
                    .line_height(px(32.0))
                    .text_color(p.text_primary)
                    .child(self.0.label.clone()),
            )
    }
}

/// La rangée en cours de glisser (la liste, le rang) : posée au départ du geste.
#[derive(Default)]
struct Held(Option<(SharedString, usize)>);

impl Global for Held {}

/// Cette rangée est-elle celle qu'on tient ? (Elle s'estompe.)
pub fn held(list: &SharedString, index: usize, cx: &App) -> bool {
    cx.has_active_drag()
        && cx
            .try_global::<Held>()
            .and_then(|held| held.0.as_ref())
            .is_some_and(|(held_list, held_index)| held_list == list && *held_index == index)
}

/// L'ordre après avoir pris `from` et l'avoir posé à la place de `to` (`moveRow`) ; rien si le
/// geste ne déplace rien.
pub fn moved<T: Clone>(items: &[T], from: usize, to: usize) -> Option<Vec<T>> {
    if from == to || from >= items.len() || to >= items.len() {
        return None;
    }
    let mut order = items.to_vec();
    let item = order.remove(from);
    order.insert(to, item);
    Some(order)
}

/// Rend `row` RÉORDONNABLE : elle se prend, reçoit, et dit le déplacement (`from`, `to`) au lâcher.
/// Elle doit porter un liseré transparent de `RING` (`.border(px(sortable::RING))`) : la cible le
/// colore, rien ne bouge.
pub fn row(
    row: Stateful<Div>,
    item: Sortable,
    on_move: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let p = theme::palette();
    let (list, index) = (item.list.clone(), item.index);
    let (over_list, drop_list) = (list.clone(), list.clone());
    let width = item.width.clone();
    row.relative()
        // La largeur de la rangée, pour ce qui suivra le pointeur.
        .child(
            canvas(move |bounds, _, _| width.set(bounds.size.width), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .when(held(&list, index, cx), |row| row.opacity(HELD_OPACITY))
        .on_drag(item, |item, _, _, cx| {
            cx.set_global(Held(Some((item.list.clone(), item.index))));
            cx.new(|_| Ghost(item.clone()))
        })
        // La cible : une AUTRE rangée de la même liste.
        .drag_over::<Sortable>(move |style, dragged, _, _| {
            if dragged.list == over_list && dragged.index != index {
                style.bg(p.accent_soft).border_color(p.accent)
            } else {
                style
            }
        })
        .on_drop(move |dragged: &Sortable, window, cx| {
            if dragged.list == drop_list && dragged.index != index {
                on_move(dragged.index, index, window, cx);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::moved;

    #[test]
    fn a_dropped_row_takes_the_place_of_the_one_it_lands_on() {
        let rows = ["a", "b", "c", "d"];
        assert_eq!(moved(&rows, 0, 2).unwrap(), ["b", "c", "a", "d"]);
        assert_eq!(moved(&rows, 3, 0).unwrap(), ["d", "a", "b", "c"]);
        assert_eq!(moved(&rows, 1, 2).unwrap(), ["a", "c", "b", "d"]);
        // Posée sur elle-même, ou hors de la liste : rien ne change.
        assert_eq!(moved(&rows, 2, 2), None);
        assert_eq!(moved(&rows, 0, 4), None);
    }
}

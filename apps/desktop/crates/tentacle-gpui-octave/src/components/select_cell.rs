//! La case d'une rangée de titre EN SÉLECTION, à la place de son numéro. Un clic coche ou décoche ; avec Maj, il étend
//! depuis l'ancre. On entre en sélection par « Sélectionner » (la tête de la liste, le menu d'un titre) ou par un
//! Cmd-clic.

use gpui::{AnyElement, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::{components, t};

use super::track_row::RowState;

/// La case, ou rien hors d'une sélection.
pub fn select_cell(id: &SharedString, title: &str, state: &RowState) -> Option<AnyElement> {
    let on_select = state.on_select.clone().filter(|_| state.selecting || state.selected)?;
    Some(
        div()
            .id(SharedString::from(format!("{id}-select")))
            .flex()
            .w(px(28.0))
            .h_8()
            .flex_none()
            .items_center()
            .cursor_pointer()
            .tooltip(components::tip(t!("music:selection.select", title = title.to_owned())))
            .child(components::check(state.selected))
            .on_click(move |event, _, cx| {
                cx.stop_propagation();
                on_select(if event.modifiers().shift { "range" } else { "toggle" }, cx);
            })
            .into_any_element(),
    )
}

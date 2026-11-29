//! La case de sélection d'une rangée de titre — `SelectCell` (`components/TrackRow.tsx`) : dans la colonne de 24 de
//! la rangée, une case de 16 (bord tertiaire ; cochée : l'accent et la coche), révélée au survol, toujours visible
//! quand la liste est en sélection. Un clic coche ou décoche ; avec Maj, il étend depuis l'ancre.

use gpui::{AnyElement, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t};

use super::track_row::RowState;
use crate::theme as oc;

/// La case de sélection (`SelectCell`, colonne de 24) : au survol, ou toujours en sélection ; cochée, l'accent.
pub fn select_cell(id: &SharedString, title: &str, reveal: f32, state: &RowState) -> AnyElement {
    let Some(on_select) = state.on_select.clone() else {
        return div().w_6().flex_none().into_any_element();
    };
    let oc = oc::palette();
    let p = oc.base;
    let shown = if state.selecting || state.selected { 1.0 } else { reveal };
    let mark = div()
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(if state.selected {
            gpui::transparent_black()
        } else {
            gpui::Hsla::from(p.text_tertiary)
        })
        .when(state.selected, |mark| {
            mark.bg(oc.accent).child(icon(Icon::CheckBold, px(12.0), p.on_accent))
        });
    div()
        .id(SharedString::from(format!("{id}-select")))
        .flex()
        .w_6()
        .h_8()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .cursor_pointer()
        .opacity(shown)
        .tooltip(components::tip(t!("music:selection.select", title = title.to_owned())))
        .child(mark)
        .on_click(move |event, _, cx| {
            cx.stop_propagation();
            on_select(if event.modifiers().shift { "range" } else { "toggle" }, cx);
        })
        .into_any_element()
}

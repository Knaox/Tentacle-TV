//! La barre d'une playlist ou des titres likés — `listOrder/ListToolbar.tsx` et `SortMenu.tsx` : chercher dans la
//! liste, filtrer (seulement les puces qui ont un sens pour elle, données par la règle du moteur), trier (« Trier
//! par » : un choix par tri, puis les deux sens du tri choisi, dits en mots). Pendant une recherche ou un filtre,
//! le compte dit ce qui reste. Le menu « Trier par » : `list_sort.rs`.

use gpui::{AnyElement, App, Entity, Focusable, SharedString, Window, div, prelude::*, px};
use gpui_base::input::InputState;
use serde_json::Value;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{components, t};

use crate::data::list_view;
use crate::theme as oc;

// Le menu de tri vit à côté (`SortMenu.tsx`) ; Échap le ferme toujours par ici (le lecteur l'appelle ainsi).
pub use super::list_sort::close_any;
use super::list_sort::sort_button;

pub struct Toolbar<'a> {
    pub key: &'a str,
    pub input: &'a Entity<InputState>,
    pub told: &'a Value,
    pub prefs: &'a Value,
    pub shown: usize,
    pub total: usize,
}

fn search(key: &str, input: &Entity<InputState>, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let oc = oc::palette();
    let has_text = !input.read(cx).value().is_empty();
    let focused = input.read(cx).focus_handle(cx).is_focused(window);
    let (clear, list) = (input.clone(), key.to_owned());
    div()
        .relative()
        .flex()
        .items_center()
        .h_9()
        .w(px(288.0))
        .min_w_0()
        .rounded_full()
        .border_1()
        .border_color(if focused { oc.accent } else { oc.line })
        .bg(p.fill_subtle)
        .pl_9()
        .pr_9()
        .text_sm()
        .text_color(p.text_primary)
        .child(
            div()
                .absolute()
                .left_3()
                .child(icon(Icon::MagnifyingGlass, px(16.0), p.text_tertiary)),
        )
        .child(div().flex_1().min_w_0().child(components::ThemedInput::new(input)))
        .children(has_text.then(|| {
            div()
                .id(SharedString::from(format!("octave-list-clear-{key}")))
                .absolute()
                .right_1()
                .flex()
                .size_7()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .tooltip(components::tip(t!("music:listOrder.clearSearch")))
                .child(icon(Icon::X, px(14.0), p.text_tertiary))
                .on_click(move |_, window, cx| {
                    clear.update(cx, |state, cx| state.set_value("", window, cx));
                    list_view::set_query(&list, String::new(), cx);
                })
        }))
        .into_any_element()
}

fn chip(key: &str, filter: &str, active: bool) -> AnyElement {
    let p = theme::palette();
    let oc = oc::palette();
    let (list, value) = (key.to_owned(), filter.to_owned());
    div()
        .id(SharedString::from(format!("octave-list-filter-{key}-{filter}")))
        .flex()
        .items_center()
        .h_8()
        .px_3()
        .rounded_full()
        .cursor_pointer()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM)
        .when(active, |chip| chip.bg(oc.selected).text_color(p.text_primary))
        .when(!active, |chip| {
            chip.bg(p.fill_subtle)
                .text_color(p.text_secondary)
                .hover(move |style| style.text_color(p.text_primary))
        })
        .child(t!(&format!("music:listOrder.filter.{filter}")))
        .on_click(move |_, _, cx| list_view::set_filter(&list, &value, cx))
        .into_any_element()
}

/// La barre : recherche, puces (s'il y en a plus que « Tout »), compte, et le tri à droite.
pub fn toolbar(bar: Toolbar, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let filters: Vec<&str> = bar.told["filters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let active = bar.told["filter"].as_str().unwrap_or("all");
    let chips: Vec<AnyElement> = if filters.len() > 1 {
        filters
            .iter()
            .map(|filter| chip(bar.key, filter, *filter == active))
            .collect()
    } else {
        Vec::new()
    };
    let count = (bar.shown != bar.total).then(|| {
        div().text_sm().text_color(p.text_tertiary).child(t!(
            "music:listOrder.count",
            count = bar.shown,
            total = bar.total
        ))
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .px_2()
        .pb_3()
        .child(search(bar.key, bar.input, window, cx))
        .child(div().flex().flex_wrap().items_center().gap_2().children(chips))
        .children(count)
        .child(div().flex_1())
        .child(sort_button(bar.key, bar.told, bar.prefs, cx))
        .into_any_element()
}

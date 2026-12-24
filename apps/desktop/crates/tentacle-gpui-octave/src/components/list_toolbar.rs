//! La barre d'une playlist ou des titres likés — `listOrder/ListToolbar.tsx` et `SortMenu.tsx` : chercher dans la
//! liste, filtrer (seulement les puces qui ont un sens pour elle, données par la règle du moteur), trier (« Trier
//! par » : un choix par tri, puis les deux sens du tri choisi, dits en mots). Pendant une recherche ou un filtre,
//! le compte dit ce qui reste. Le menu « Trier par » : `list_sort.rs`.

use gpui::{AnyElement, App, Entity, SharedString, div, prelude::*, px};
use gpui_base::input::InputState;
use serde_json::Value;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{components, t};

use crate::data::list_view;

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
    /// Ce que la page ajoute avant le tri (« Enrichir »).
    pub tools: Option<AnyElement>,
}

fn chip(key: &str, filter: &str, active: bool) -> AnyElement {
    let (list, value) = (key.to_owned(), filter.to_owned());
    components::Chip::new(
        SharedString::from(format!("octave-list-filter-{key}-{filter}")),
        t!(&format!("music:listOrder.filter.{filter}")),
    )
    .on(active)
    .on_click(move |_, _, cx| list_view::set_filter(&list, &value, cx))
    .into_any_element()
}

/// La barre : recherche, puces (s'il y en a plus que « Tout »), compte, et le tri à droite.
pub fn toolbar(bar: Toolbar, cx: &mut App) -> AnyElement {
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
        .pb(px(18.0))
        .child(
            div()
                .w(px(320.0))
                .max_w_full()
                .child(components::SearchField::new(bar.input).small()),
        )
        .child(div().flex().flex_wrap().items_center().gap_2().children(chips))
        .children(count)
        .child(div().flex_1())
        .children(bar.tools)
        .child(sort_button(bar.key, bar.told, bar.prefs, cx))
        .into_any_element()
}

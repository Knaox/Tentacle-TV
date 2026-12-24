//! Le menu « Trier par » d'une playlist ou des titres likés — `listOrder/SortMenu.tsx` : un choix par tri, puis les
//! deux sens du tri choisi, dits en mots ; un seul menu ouvert à la fois (la clé de sa liste), Échap le ferme. La
//! barre qui le porte : `list_toolbar.rs`.

use gpui::{AnyElement, App, Global, IntoElement, SharedString, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Chip, MenuItem, dropdown_right, menu, menu_label, menu_separator};
use tentacle_gpui_kit::{Icon, t};

use crate::data::list_view;

/// Le menu « Trier par » ouvert (la clé de sa liste).
#[derive(Default)]
struct OpenSort(Option<String>);

impl Global for OpenSort {}

fn set_open(key: Option<String>, cx: &mut App) {
    cx.set_global(OpenSort(key));
    crate::components::fade::poke(cx);
}

/// Échap : ferme le menu de tri ouvert.
pub fn close_any(cx: &mut App) -> bool {
    let open = cx.try_global::<OpenSort>().is_some_and(|open| open.0.is_some());
    if open {
        set_open(None, cx);
    }
    open
}

fn menu_item(id: String, label: String, checked: bool, pick: impl Fn(&mut App) + 'static) -> AnyElement {
    MenuItem::new(SharedString::from(id), label)
        .checked(checked)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            pick(cx);
            set_open(None, cx);
        })
        .into_any_element()
}

fn sort_panel(key: &str, told: &Value, prefs: &Value) -> impl IntoElement {
    let current = prefs["sort"].as_str().unwrap_or("custom").to_owned();
    let direction = prefs["direction"].as_str().unwrap_or("asc").to_owned();
    let mut rows: Vec<AnyElement> = vec![menu_label(t!("music:listOrder.sortMenu")).into_any_element()];
    for sort in told["sorts"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        // Un AUTRE tri se prend dans son sens naturel ; le même garde le sens actuel.
        let (list, chosen) = (key.to_owned(), sort.to_owned());
        let next = if sort == current {
            direction.clone()
        } else {
            list_view::default_direction(sort).to_owned()
        };
        rows.push(menu_item(
            format!("octave-list-sort-{key}-{sort}"),
            t!(&format!("music:listOrder.sort.{sort}")),
            sort == current,
            move |cx| list_view::sort(&list, &chosen, &next, cx),
        ));
    }
    if current != "custom" {
        rows.push(menu_separator().into_any_element());
        let both = if list_view::default_direction(&current) == "asc" {
            ["asc", "desc"]
        } else {
            ["desc", "asc"]
        };
        for side in both {
            let (list, chosen, value) = (key.to_owned(), current.clone(), side.to_owned());
            rows.push(menu_item(
                format!("octave-list-dir-{key}-{side}"),
                t!(&format!("music:listOrder.direction.{current}.{side}")),
                side == direction,
                move |cx| list_view::sort(&list, &chosen, &value, cx),
            ));
        }
    }
    menu().w(px(256.0)).children(rows)
}

pub(super) fn sort_button(key: &str, told: &Value, prefs: &Value, cx: &App) -> AnyElement {
    let sort = prefs["sort"].as_str().unwrap_or("custom");
    let label = t!(&format!("music:listOrder.sort.{sort}"));
    let open = cx.try_global::<OpenSort>().and_then(|open| open.0.as_deref()) == Some(key);
    let toggle = key.to_owned();
    let button = Chip::new(SharedString::from(format!("octave-list-sort-{key}")), label.clone())
        .trailing(Icon::ArrowsDownUp)
        // Menu ouvert, la bulle du bouton se tait : elle en couvrait la tête.
        .title(if open {
            String::new()
        } else {
            t!("music:listOrder.sortButton", sort = label)
        })
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let open = cx.try_global::<OpenSort>().and_then(|open| open.0.clone());
            set_open((open.as_deref() != Some(toggle.as_str())).then(|| toggle.clone()), cx);
        });
    if !open {
        return button.into_any_element();
    }
    let id = SharedString::from(format!("octave-list-sort-panel-{key}"));
    let panel = sort_panel(key, told, prefs);
    dropdown_right(id, true, button, panel, |_, _, cx| set_open(None, cx))
        .flex_none()
        .into_any_element()
}

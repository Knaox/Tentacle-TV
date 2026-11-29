//! Le menu « Trier par » d'une playlist ou des titres likés — `listOrder/SortMenu.tsx` : un choix par tri, puis les
//! deux sens du tri choisi, dits en mots ; un seul menu ouvert à la fois (la clé de sa liste), Échap le ferme. La
//! barre qui le porte : `list_toolbar.rs`.

use gpui::{Anchor, AnyElement, App, Global, SharedString, anchored, deferred, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{components, t};

use crate::data::list_view;
use crate::theme as oc;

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
    let p = theme::palette();
    let oc = oc::palette();
    div()
        .id(SharedString::from(id))
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(oc::RADIUS_NAV)
        .cursor_pointer()
        .text_sm()
        .text_color(p.text_primary)
        .hover(move |style| style.bg(oc.hover))
        .child(
            div()
                .flex()
                .size_4()
                .flex_none()
                .items_center()
                .justify_center()
                .children(checked.then(|| icon(Icon::Check, px(16.0), oc.accent))),
        )
        .child(label)
        .on_click(move |_, _, cx| {
            pick(cx);
            set_open(None, cx);
        })
        .into_any_element()
}

fn sort_panel(key: &str, told: &Value, prefs: &Value) -> AnyElement {
    let p = theme::palette();
    let oc = oc::palette();
    let current = prefs["sort"].as_str().unwrap_or("custom").to_owned();
    let direction = prefs["direction"].as_str().unwrap_or("asc").to_owned();
    let mut rows: Vec<AnyElement> = vec![
        div()
            .px_3()
            .pt_2()
            .pb_1()
            .text_xs()
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_tertiary)
            .child(t!("music:listOrder.sortMenu").to_uppercase())
            .into_any_element(),
    ];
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
        rows.push(div().mx_2().my(px(6.0)).h(px(1.0)).bg(oc.line).into_any_element());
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
    div()
        .id(SharedString::from(format!("octave-list-sort-panel-{key}")))
        .occlude()
        .mt(px(6.0))
        .w(px(256.0))
        .p(px(6.0))
        .flex()
        .flex_col()
        .rounded(theme::RADIUS_XL)
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .on_mouse_down_out(|_, _, cx| set_open(None, cx))
        .children(rows)
        .into_any_element()
}

pub(super) fn sort_button(key: &str, told: &Value, prefs: &Value, cx: &App) -> AnyElement {
    let p = theme::palette();
    let sort = prefs["sort"].as_str().unwrap_or("custom");
    let label = t!(&format!("music:listOrder.sort.{sort}"));
    let open = cx.try_global::<OpenSort>().and_then(|open| open.0.as_deref()) == Some(key);
    let toggle = key.to_owned();
    let button = div()
        .id(SharedString::from(format!("octave-list-sort-{key}")))
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h_9()
        .px_3()
        .rounded_full()
        .cursor_pointer()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_secondary)
        .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
        .tooltip(components::tip(t!("music:listOrder.sortButton", sort = label.clone())))
        .child(div().max_w(px(160.0)).truncate().child(label))
        .child(icon(Icon::ArrowsDownUp, px(16.0), p.text_secondary))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let open = cx.try_global::<OpenSort>().and_then(|open| open.0.clone());
            set_open((open.as_deref() != Some(toggle.as_str())).then(|| toggle.clone()), cx);
        });
    let mut anchor = div().relative().flex_none().child(button);
    if open {
        anchor = anchor.child(
            div().absolute().right_0().top_full().child(
                deferred(
                    anchored()
                        .anchor(Anchor::TopRight)
                        .snap_to_window_with_margin(px(8.0))
                        .child(sort_panel(key, told, prefs)),
                )
                .with_priority(1),
            ),
        );
    }
    anchor.into_any_element()
}

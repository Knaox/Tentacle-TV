//! Le menu d'une collection gardée (`KeepCollectionButton`, gardée ou en défaut) : la place prise, garder
//! les titres qui manquent (retirés un à un, ajoutés depuis), réessayer, retirer (ce qu'un autre album ou
//! une autre playlist retient reste) et la place que le retrait rend. Sous le bouton, bord gauche aligné,
//! à l'encre opaque des menus d'Octave ; un appui ailleurs le referme.

use gpui::{AnyElement, App, Global, SharedString, deferred, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{t, theme};

use super::keep_button::{KeepSubject, kept_line};
use crate::data::offline;
use crate::theme as oc;

#[derive(Default)]
struct Open(Option<String>);

impl Global for Open {}

pub fn is_open(key: &str, cx: &App) -> bool {
    cx.try_global::<Open>()
        .is_some_and(|open| open.0.as_deref() == Some(key))
}

fn set(key: Option<String>, cx: &mut App) {
    cx.set_global(Open(key));
    crate::components::fade::poke(cx);
}

/// Échap : ferme le menu ouvert, s'il y en a un.
pub fn close_any(cx: &mut App) -> bool {
    let open = cx.try_global::<Open>().is_some_and(|open| open.0.is_some());
    if open {
        set(None, cx);
    }
    open
}

pub fn toggle(key: &str, cx: &mut App) {
    let next = (!is_open(key, cx)).then(|| key.to_owned());
    set(next, cx);
}

/// Une ligne (`ITEM` : `gap-3 rounded-[10px] px-3 py-2 text-sm`), qui referme le menu.
fn item(
    id: String,
    glyph: Icon,
    label: String,
    danger: bool,
    trailing: Option<String>,
    run: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let ink = if danger { p.status_error_fg } else { p.text_primary };
    div()
        .id(SharedString::from(id))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .py_2()
        .text_sm()
        .text_color(ink)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .child(icon(glyph, px(16.0), if danger { ink } else { p.text_tertiary }))
        .child(div().flex_1().min_w_0().child(label))
        .children(trailing.map(|size| div().pl_2().text_xs().text_color(p.text_tertiary).child(size)))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            set(None, cx);
            run(cx);
        })
        .into_any_element()
}

pub fn menu(subject: &KeepSubject, told: &Value, collection: Value, retry: bool) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let key = collection["key"].as_str().unwrap_or_default().to_owned();
    let mut rows: Vec<AnyElement> = vec![
        div()
            .px_3()
            .py_2()
            .text_xs()
            .text_color(p.text_tertiary)
            .child(kept_line(told))
            .into_any_element(),
    ];
    let missing: Vec<_> = told["missing"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|at| at.as_u64().and_then(|at| subject.tracks.get(at as usize)).cloned())
        .collect();
    if !missing.is_empty() {
        let label = t!("musicOffline:keepMissing", count = missing.len());
        let collection = collection.clone();
        rows.push(item(
            format!("{key}-missing"),
            Icon::DownloadSimple,
            label,
            false,
            None,
            move |cx| offline::keep(&missing, collection.clone(), cx),
        ));
    }
    if retry {
        let tracks = subject.tracks.to_vec();
        let collection = collection.clone();
        rows.push(item(
            format!("{key}-retry"),
            Icon::ArrowCounterClockwise,
            t!("musicOffline:retry"),
            false,
            None,
            move |cx| offline::keep(&tracks, collection.clone(), cx),
        ));
    }
    let own: Vec<i64> = told["ownFileIds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
        .collect();
    let freed = told["freedBytes"].as_i64().filter(|bytes| *bytes > 0);
    let remove_label = t!(if subject.kind == "album" {
        "musicOffline:removeAlbum"
    } else {
        "musicOffline:removePlaylist"
    });
    let frees = freed.map(|bytes| t!("musicOffline:size.frees", size = offline::size(Some(bytes))));
    let whole = key.clone();
    rows.push(item(
        format!("{key}-remove"),
        Icon::Trash,
        remove_label,
        true,
        frees,
        move |cx| offline::remove(own.clone(), Some(whole.clone()), cx),
    ));
    let panel = div()
        .id(SharedString::from(format!("{key}-keep-menu")))
        .occlude()
        .mt(px(6.0))
        .w_64()
        .p(px(6.0))
        .flex()
        .flex_col()
        .rounded(theme::RADIUS_XL)
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .on_mouse_down_out(|_, _, cx| set(None, cx))
        .children(rows);
    div()
        .absolute()
        .left_0()
        .top_full()
        .child(deferred(gpui::anchored().snap_to_window_with_margin(px(8.0)).child(panel)).with_priority(1))
        .into_any_element()
}

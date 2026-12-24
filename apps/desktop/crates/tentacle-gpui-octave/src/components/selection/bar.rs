//! La barre d'une sélection — `actions/selection/SelectionBar.tsx` : un îlot d'encre de menu qui flotte au bas de la
//! page, au-dessus du lecteur ; « × », combien de titres, « Tout sélectionner » (s'il en reste), un filet, puis les
//! gestes que le moteur offre (`selectionActions`) — ajouter à une playlist, lire ensuite, ajouter à la file,
//! aimer / ne plus aimer, retirer d'ici (à la couleur de danger). Un geste fait, la sélection se referme.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, components, t};

use super::{Store, chosen_tracks};
use crate::player::actions;
use crate::theme as oc;

fn glyph(id: &str) -> Icon {
    match id {
        "addToPlaylist" => Icon::ListPlus,
        "playNext" => Icon::ArrowLineUp,
        "enqueue" => Icon::ArrowLineDown,
        "like" => Icon::Heart,
        "unlike" => Icon::HeartBreak,
        _ => Icon::MinusCircle,
    }
}

/// Un geste groupé, sur les titres choisis (dans l'ordre de la liste).
fn run(id: &str, cx: &mut App) {
    let Some(list) = cx.try_global::<Store>().and_then(|store| store.list.clone()) else {
        return;
    };
    let tracks = chosen_tracks(&list, cx);
    match id {
        "addToPlaylist" => crate::views::playlist_chooser::open(tracks, cx),
        "playNext" => actions::play_next(&tracks, true, cx),
        "enqueue" => actions::play_next(&tracks, false, cx),
        "like" | "unlike" => {
            let keys = cx
                .try_global::<Store>()
                .map(|store| store.like_keys.clone())
                .unwrap_or_default();
            for track in tracks.iter().filter(|track| keys.contains(&track.key)) {
                crate::data::likes::toggle(track, cx);
            }
        }
        // Un geste, un avis, « Annuler » (`usePlaylistRemoval`).
        "remove" => {
            if let Some(from) = &list.removable {
                let keys = tracks.iter().map(|track| track.key.clone()).collect();
                crate::data::playlist_removal::remove_tracks(from.playlist.clone(), from.name.clone(), keys, cx);
            }
        }
        _ => {}
    }
    super::clear(cx);
}

/// Un geste de la barre ; `show_label` faux : l'icône seule (le mot en bulle), comme « × ».
fn action(
    id: SharedString,
    glyph: Icon,
    label: String,
    danger: bool,
    show_label: bool,
    on_click: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let tone = if danger { p.status_error_fg } else { p.text_primary };
    div()
        .id(id.clone())
        .relative()
        .flex()
        .min_h(px(44.0))
        .flex_none()
        .items_center()
        .gap_2()
        .rounded_full()
        .px_3()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM)
        .text_color(tone)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .tooltip(components::tip(label.clone()))
        .children(bench::probe(id))
        .when(!show_label, |button| button.w(px(44.0)).justify_center().px_0())
        .child(icon(glyph, px(16.0), tone))
        .when(show_label, |button| button.child(label))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            on_click(cx);
        })
        .into_any_element()
}

/// La barre, ou rien hors d'une sélection.
pub fn bar(cx: &App) -> Option<AnyElement> {
    let store = cx.try_global::<Store>()?;
    let list = store.list.as_ref().filter(|_| store.selecting)?;
    let count = super::keys(&store.state).len();
    let total = list.tracks.len();
    let oc = oc::palette();
    let p = oc.base;
    let mut row: Vec<AnyElement> = vec![
        action(
            SharedString::from("octave-selection-clear"),
            Icon::X,
            t!("music:selection.clear"),
            false,
            false,
            super::clear,
        ),
        div()
            .flex_none()
            .px_2()
            .text_sm()
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .child(t!("music:selection.count", count = count))
            .into_any_element(),
    ];
    if count < total {
        row.push(action(
            SharedString::from("octave-selection-all"),
            Icon::Checks,
            t!("music:selection.selectAll"),
            false,
            true,
            super::select_all,
        ));
    }
    row.push(div().mx_1().h_6().w(px(1.0)).flex_none().bg(oc.line).into_any_element());
    if count == 0 {
        row.push(
            div()
                .px_2()
                .text_sm()
                .text_color(p.text_tertiary)
                .child(t!("music:selection.none"))
                .into_any_element(),
        );
    }
    for entry in &store.actions {
        let id = entry.id.clone();
        row.push(action(
            SharedString::from(format!("octave-selection-{id}")),
            glyph(&id),
            t!(&format!("music:{}", entry.label)),
            entry.destructive,
            true,
            move |cx| run(&id, cx),
        ));
    }
    Some(
        div()
            .id("octave-selection-bar")
            .occlude()
            .absolute()
            .left(tentacle_gpui_kit::page::bleed())
            .right(px(8.0))
            .bottom(oc::DOCK_HEIGHT + oc::DOCK_BOTTOM * 2.0)
            .flex()
            .justify_center()
            .px_2()
            .child(
                div()
                    .flex()
                    .max_w_full()
                    .items_center()
                    .gap(px(2.0))
                    .rounded_full()
                    .p_1()
                    .bg(oc.ink_menu)
                    .shadow(oc::shadow_menu())
                    .children(row),
            )
            .into_any_element(),
    )
}

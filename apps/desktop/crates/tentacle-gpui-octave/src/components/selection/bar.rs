//! La barre d'une sélection — `actions/selection/SelectionBar.tsx` : un îlot d'encre de menu qui flotte au bas de la
//! page, au-dessus du lecteur ; « × », combien de titres, « Tout sélectionner » (s'il en reste), un filet, puis les
//! gestes que le moteur offre (`selectionActions`) — ajouter à une playlist, lire ensuite, ajouter à la file,
//! aimer / ne plus aimer, retirer d'ici (à la couleur de danger). Un geste fait, la sélection se referme.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, float_bar};
use tentacle_gpui_kit::{Icon, t};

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

/// Un geste de la barre.
fn action(
    id: SharedString,
    glyph: Icon,
    label: String,
    danger: bool,
    on_click: impl Fn(&mut App) + 'static,
) -> AnyElement {
    Button::new(id, label)
        .variant(if danger {
            ButtonVariant::Danger
        } else {
            ButtonVariant::Ghost
        })
        .size(ButtonSize::Small)
        .icon(glyph)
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
    let mut row: Vec<AnyElement> = Vec::new();
    if count < total {
        row.push(action(
            SharedString::from("octave-selection-all"),
            Icon::Checks,
            t!("music:selection.selectAll"),
            false,
            super::select_all,
        ));
    }
    for entry in &store.actions {
        let id = entry.id.clone();
        row.push(action(
            SharedString::from(format!("octave-selection-{id}")),
            glyph(&id),
            t!(&format!("music:{}", entry.label)),
            entry.destructive,
            move |cx| run(&id, cx),
        ));
    }
    let said = if count == 0 {
        t!("music:selection.none")
    } else {
        t!("music:selection.count", count = count)
    };
    let close = IconButton::new("octave-selection-clear", Icon::X)
        .size(ButtonSize::Small)
        .title(t!("music:selection.clear"))
        .on_click(|_, _, cx| {
            cx.stop_propagation();
            super::clear(cx);
        });
    let bar = float_bar::bar("octave-selection-bar")
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .ml(px(-10.0))
                .child(close)
                .child(float_bar::count(said)),
        )
        .child(float_bar::gestures().children(row));
    Some(
        float_bar::at_foot(oc::DOCK_HEIGHT + oc::DOCK_BOTTOM * 2.0, bar)
            .left(tentacle_gpui_kit::page::bleed())
            .into_any_element(),
    )
}

//! Deux façons d'atteindre les gestes d'une collection sans son bouton « … » : le menu ouvert au POINTEUR (une
//! playlist de la colonne, au clic droit), et « Partager » dit en toutes lettres dans la tête d'une playlist.
use gpui::{AnyElement, App, anchored, deferred, div, prelude::*, px};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{components, t};

use super::collection_menu;
use super::collection_subject::{Subject, run};
use crate::data::models::Playlist;

/// Le menu ouvert au pointeur : à poser par la coquille d'Octave, par-dessus tout.
pub fn floating(cx: &mut App) -> Option<AnyElement> {
    let (subject, at) = collection_menu::floating(cx)?;
    let context = subject.context(cx)?;
    let actions = collection_menu::offered(context, cx);
    if actions.is_empty() {
        return None;
    }
    let list = div()
        .id("octave-floating-menu")
        .occlude()
        .on_mouse_down_out(|_, _, cx| collection_menu::set_open(None, cx))
        .child(collection_menu::panel(&actions, &[], &subject));
    let list = tentacle_gpui_kit::motion::fade_in(
        "octave-floating-menu-in",
        list,
        tentacle_gpui_kit::theme::DURATION_MENU_IN,
    );
    let place = anchored().position(at).snap_to_window_with_margin(px(8.0)).child(list);
    Some(deferred(place).with_priority(2).into_any_element())
}

/// « Partager » dans la tête d'une playlist, si le moteur l'offre : ses membres là où un serveur les tient, le
/// lien sinon.
/// `compact` : le rond, quand la rangée de gestes manque de place.
pub fn share_button(playlist: &Playlist, compact: bool, cx: &mut App) -> Option<AnyElement> {
    let subject = Subject::Playlist(playlist.clone());
    let actions = collection_menu::offered(subject.context(cx)?, cx);
    let id = ["shareWith", "members", "shareLink"]
        .into_iter()
        .find(|wanted| actions.iter().any(|action| action.id == *wanted))?;
    if compact {
        let button = super::collection_header::round("octave-share", Icon::ShareNetwork, t!("mueOctave:share"));
        return Some(
            button
                .on_click(move |_, _, cx| run(id, &subject, cx))
                .into_any_element(),
        );
    }
    Some(
        components::Button::new("octave-share", t!("mueOctave:share"))
            .size(components::ButtonSize::Large)
            .icon(Icon::ShareNetwork)
            .on_click(move |_, _, cx| run(id, &subject, cx))
            .into_any_element(),
    )
}

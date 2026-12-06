//! Le chat RETIENT les commandes du lecteur (06/12, demande 4 de Damien : « quand j'écris dans le chat
//! ou interagis avec le chat watch together on doit pas avoir l'overlay qui disparaît »).
//!
//! Sur `/watch/*` le chat s'efface avec les commandes du lecteur ; or il arrête le survol de ce qu'il
//! couvre (`Floats`), et le lecteur ne voyait aucun geste fait dedans : 3 s après le dernier mouvement
//! sur l'image, tout disparaissait sous la main, saisie comprise. Ici, sans dépendre du lecteur (la
//! règle et son état sont au kit, `playback::controls_hold`) :
//! - à chaque dessin, le chat dit s'il retient : saisie focalisée, sélecteur d'emoji ou de GIF ouvert,
//!   panneau tenu (déplacé, redimensionné) ;
//! - chaque survol, clic ou défilement sur sa bulle ou son panneau, et chaque frappe, est un geste :
//!   le délai de masquage repart de là.
use gpui::{App, Entity, Focusable, InteractiveElement, Window};
use tentacle_gpui_kit::components::InputState;
use tentacle_gpui_kit::playback;

use super::Chat;

/// À chaque dessin du chat. `hidden` : effacé avec les commandes (rien ne peut y avoir le focus).
pub(super) fn report(chat: &Chat, hidden: bool, window: &Window, cx: &App) {
    let open = chat.view.as_ref().is_some_and(|view| view.open);
    let typing = open && chat.draft.as_ref().is_some_and(|draft| focused(draft, window, cx));
    let held = !hidden && (typing || (open && chat.picker_open) || chat.place.grab.is_some());
    playback::report_controls_hold(held);
}

fn focused(draft: &Entity<InputState>, window: &Window, cx: &App) -> bool {
    draft.read(cx).focus_handle(cx).is_focused(window)
}

/// La bulle ou le panneau : chaque survol, clic ou défilement y est un geste pour le lecteur.
pub(super) fn watched<E: InteractiveElement>(element: E) -> E {
    element
        .on_mouse_move(|_, _, _| playback::note_controls_activity())
        .on_any_mouse_down(|_, _, _| playback::note_controls_activity())
        .on_scroll(|_, _, _| playback::note_controls_activity())
}

/// Une frappe dans le champ.
pub(super) fn typed() {
    playback::note_controls_activity();
}

//! Le pointeur QUITTE la fenêtre (retour de Damien du 06/12 : « quand je focus une carte et que je
//! change de fenêtre avec ma souris ou que je vais sur le PiP, le preview trailer se déclenche »).
//!
//! GPUI (0.3.11) retire bien le survol à la sortie (`MouseExitEvent`), mais GARDE la dernière place
//! vue du pointeur (`Window::mouse_position`) — et chaque image refait le survol depuis elle
//! (`Window::draw` › `mouse_hit_test`, puis l'écouteur `on_hover` de chaque élément peint). La page
//! qui se redessine après la sortie (le fondu de la carte quittée, une animation, une vidéo)
//! ressurvole donc l'élément qui était sous le pointeur : la carte reprend son survol et son aperçu
//! part sous un pointeur absent. Le PiP sous Linux et Windows le corrigeait déjà pour lui
//! (`tentacle-gpui-player/src/pip/view_pull.rs`, 04/12) ; ce guet le fait pour toute fenêtre qui
//! le porte : à la sortie, un mouvement factice, loin dehors, dit à GPUI où le pointeur n'est plus.
//!
//! Jamais pendant un appui (un glisser qui sort de la fenêtre garde son suivi : AppKit, Wayland et
//! Windows y envoient la suite des mouvements) ni pendant un glisser de GPUI.
use std::cell::Cell;

use gpui::{
    DispatchPhase, IntoElement, Modifiers, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, PlatformInput,
    Styled, Window, canvas, point, px,
};

/// Où GPUI croit le pointeur après sa sortie : loin de tout élément de toute fenêtre.
pub const AWAY: f32 = -10_000.0;

thread_local! {
    /// Un bouton est tenu : la souris est UNE pour toutes les fenêtres de l'application (le
    /// relâché revient à la fenêtre de l'appui).
    static PRESSED: Cell<bool> = const { Cell::new(false) };
}

/// La sortie se dit-elle à GPUI ? Pas pendant un appui ni un glisser.
pub fn tells_departure(pressed: bool, dragging: bool) -> bool {
    !pressed && !dragging
}

/// Le mouvement factice d'un pointeur parti.
pub fn departure(modifiers: Modifiers) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(AWAY), px(AWAY)),
        pressed_button: None,
        modifiers,
    })
}

/// Le guet, posé une fois dans la RACINE d'une fenêtre : des écouteurs de fenêtre, sans condition
/// de survol (rien ne les occulte).
pub fn leave_watch() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, (), window: &mut Window, _| {
            window.on_mouse_event(|event: &MouseMoveEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    PRESSED.set(event.pressed_button.is_some());
                }
            });
            window.on_mouse_event(|_: &MouseDownEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    PRESSED.set(true);
                }
            });
            window.on_mouse_event(|_: &MouseUpEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    PRESSED.set(false);
                }
            });
            window.on_mouse_event(|event: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && tells_departure(PRESSED.get(), cx.has_active_drag()) {
                    let gone = departure(event.modifiers);
                    // Après la distribution en cours : la fenêtre ne se reprête pas pendant elle.
                    window.defer(cx, move |window, cx| {
                        window.dispatch_event(gone, cx);
                    });
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
#[path = "pointer_leave_tests.rs"]
mod tests;

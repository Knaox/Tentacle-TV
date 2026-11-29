//! Les PLACES des boutons de la barre du haut, dans la fenêtre principale : un menu s'ancre au
//! bouton qui l'ouvre (`UserAvatarMenu`, `NavMorePanel` : `FloatingLayer anchor={trigger}`), une
//! zone y pose son panneau (`bar::run(action, anchor, …)`), et le banc y retrouve chaque onglet et
//! chaque bouton (`find` : `nav-tab-home`, `nav-more`, `nav-search`, `nav-avatar`…).
//!
//! Sous le verre natif, le contenu d'une capsule est rendu DEUX fois (sa place, invisible, dans la
//! fenêtre principale ; son contenu dans la fenêtre posée sur le verre) : seule la fenêtre
//! principale dit les places — celles de l'autre seraient dans SON repère.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use gpui::{Bounds, IntoElement, Pixels, SharedString, Styled, Window, WindowId, canvas};
use tentacle_gpui_kit::bench;

thread_local! {
    static MAIN: Cell<Option<WindowId>> = const { Cell::new(None) };
    static PLACES: RefCell<HashMap<SharedString, Bounds<Pixels>>> = RefCell::new(HashMap::new());
}

/// La fenêtre principale (dite par la racine, à sa naissance).
pub fn set_main(window: &Window) {
    MAIN.set(Some(window.window_handle().window_id()));
}

/// Une sonde qui couvre son parent (`relative()`) et retient sa place sous ce nom.
pub fn place(name: impl Into<SharedString>) -> impl IntoElement {
    let name: SharedString = name.into();
    canvas(
        move |bounds, window, _| {
            if MAIN.get() != Some(window.window_handle().window_id()) {
                return;
            }
            bench::mark(&name, bounds);
            PLACES.with(|places| places.borrow_mut().insert(name.clone(), bounds));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// La place d'un bouton, telle que la dernière image l'a posée.
pub fn of(name: &str) -> Option<Bounds<Pixels>> {
    PLACES.with(|places| places.borrow().get(name).copied())
}

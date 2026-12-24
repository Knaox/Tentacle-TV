//! Une ligne de navigation (la colonne, les rubriques des réglages) mène à sa page dès l'APPUI, comme la barre
//! latérale du Finder : la section s'allume et la page part sous le doigt, sans attendre qu'il se relève. Le
//! clavier, lui, passe par le clic.
//!
//! Une carte et un bouton gardent le clic : on peut y renoncer en glissant dehors.
use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, InteractiveElement, MouseButton, SharedString, Stateful, StatefulInteractiveElement, Window,
};

use super::navigate;

/// Fait `go` à l'appui de la souris, ou à Entrée et Espace.
pub fn on_press(line: Stateful<Div>, go: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    let go = Rc::new(go);
    let pressed = go.clone();
    line.on_mouse_down(MouseButton::Left, move |_, window, cx| pressed(window, cx))
        .on_click(move |event, window, cx| {
            // La souris a déjà fait partir la page : entre l'appui et le relâché, l'adresse a pu se replier sur
            // une autre (`/settings` → sa première rubrique), y retourner la quitterait.
            if !matches!(event, ClickEvent::Mouse(_)) {
                go(window, cx);
            }
        })
}

/// Une ligne qui mène à cette adresse.
pub fn leads(line: Stateful<Div>, address: impl Into<SharedString>) -> Stateful<Div> {
    let address = address.into();
    on_press(line, move |_, cx| navigate(address.as_str(), cx))
}

//! L'état vide d'une page d'Octave : celui du kit (`empty_part`) — ce qui manque, à l'affiche, une phrase, et
//! le geste qui remplit la page.

use std::rc::Rc;

use gpui::{AnyElement, App, Div, IntoElement, SharedString};
use tentacle_gpui_kit::components::{Button, empty_part};
use tentacle_gpui_kit::{Icon, route, t};

use crate::paths;

/// Un geste de l'état vide.
pub struct EmptyAction {
    pub id: &'static str,
    pub glyph: Icon,
    pub label: String,
    pub run: Rc<dyn Fn(&mut App)>,
}

impl EmptyAction {
    /// « Rechercher de la musique » (`views.findMusic`), vers la recherche.
    pub fn find_music() -> Self {
        Self {
            id: "octave-empty-find",
            glyph: Icon::MagnifyingGlass,
            label: t!("music:views.findMusic"),
            run: Rc::new(|cx| route::navigate(paths::SEARCH, cx)),
        }
    }
}

fn action(action: EmptyAction) -> AnyElement {
    let run = action.run;
    Button::new(SharedString::from(action.id), action.label)
        .icon(action.glyph)
        .on_click(move |_, _, cx| run(cx))
        .into_any_element()
}

pub fn empty(title: String, body: Option<String>, actions: Vec<EmptyAction>) -> Div {
    let body = body.filter(|body| !body.is_empty()).map(SharedString::from);
    empty_part(title, body, actions.into_iter().map(action))
}

/// Une lecture qui a échoué : ses mots, « Réessayer ». Jamais le code du refus.
pub fn error(message: String, retry: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static) -> Div {
    let again = Button::new("octave-error-retry", t!("music:common.retry")).on_click(retry);
    empty_part(message, None, [again.into_any_element()])
}

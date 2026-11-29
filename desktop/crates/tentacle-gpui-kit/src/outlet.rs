//! Les PRISES : une vue qu'une zone FABRIQUE et qu'une AUTRE monte dans son cadre — la page d'une
//! extension dans la coquille d'Octave ou dans l'administration. Aucune des deux ne dépend de
//! l'autre : la zone qui sait se DÉCLARE ici, l'hôte demande (même modèle que `bar::provide` et
//! `settings_slot`).
//!
//! ```ignore
//! // Dans `init` de la zone qui sait :
//! outlet::provide(cx, "extension.page", |nav, window, cx| page_for(nav, window, cx));
//! // Chez l'hôte, UNE fois (la vue se garde ; la lâcher l'arrête) :
//! let page = outlet::build("extension.page", "/music/requests", window, cx);
//! ```
//! Sans zone déclarée, ou `None` rendu (rien à montrer pour cet argument) : l'hôte n'affiche rien.
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyView, App, Global, Window};

type Build = Rc<dyn Fn(&str, &mut Window, &mut App) -> Option<AnyView>>;

#[derive(Default)]
struct Outlets(HashMap<&'static str, Build>);

impl Global for Outlets {}

/// Une zone fournit la vue de la prise `name` (la dernière déclarée l'emporte).
pub fn provide(
    cx: &mut App,
    name: &'static str,
    build: impl Fn(&str, &mut Window, &mut App) -> Option<AnyView> + 'static,
) {
    cx.default_global::<Outlets>().0.insert(name, Rc::new(build));
}

/// La vue de la prise `name` pour cet argument, si une zone la fournit et qu'elle a quelque chose à montrer.
pub fn build(name: &str, argument: &str, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let build = cx.try_global::<Outlets>()?.0.get(name)?.clone();
    build(argument, window, cx)
}

/// Une zone a-t-elle pris cette prise ?
pub fn provided(name: &str, cx: &App) -> bool {
    cx.try_global::<Outlets>()
        .is_some_and(|outlets| outlets.0.contains_key(name))
}

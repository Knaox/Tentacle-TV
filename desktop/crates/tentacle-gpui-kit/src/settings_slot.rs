//! Les EMPLACEMENTS des réglages : une ligne de Réglages (chez `comptes`) dont le contrôle vient
//! d'une AUTRE zone — l'emplacement, l'espace et l'arrière-plan des Téléchargements, rendus par le
//! hors ligne (`parcourir`). Aucune des deux ne dépend de l'autre : la zone qui sait FOURNIT
//! l'élément, la page des réglages le DEMANDE (même modèle que `bar::provide`).
//!
//! ```ignore
//! // Dans `init` de la zone qui sait :
//! settings_slot::provide(cx, "downloadsLocation", |window, cx| Some(location_control(window, cx)));
//! // Dans la ligne des réglages :
//! let control = settings_slot::render("downloadsLocation", window, cx);
//! ```
//! Sans zone déclarée (ou `None` rendu : pas maintenant), la ligne reste sans contrôle.
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, App, Global, Window};

type Render = Rc<dyn Fn(&mut Window, &mut App) -> Option<AnyElement>>;

#[derive(Default)]
struct Slots(HashMap<&'static str, Render>);

impl Global for Slots {}

/// Une zone fournit le contrôle de la ligne `id` (l'identifiant du catalogue ; la dernière déclarée
/// l'emporte).
pub fn provide(cx: &mut App, id: &'static str, render: impl Fn(&mut Window, &mut App) -> Option<AnyElement> + 'static) {
    cx.default_global::<Slots>().0.insert(id, Rc::new(render));
}

/// Le contrôle de la ligne `id`, s'il est fourni et qu'il a quelque chose à montrer.
pub fn render(id: &str, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let render = cx.try_global::<Slots>()?.0.get(id)?.clone();
    render(window, cx)
}

/// Une zone a-t-elle pris cette ligne ?
pub fn provided(id: &str, cx: &App) -> bool {
    cx.try_global::<Slots>().is_some_and(|slots| slots.0.contains_key(id))
}

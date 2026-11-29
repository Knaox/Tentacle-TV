//! Les EMPLACEMENTS de vue : un morceau de page dont le dessin vient d'une AUTRE zone, avec des
//! ARGUMENTS — la filmographie hors bibliothèque d'une personne, dessinée par `parcourir` (qui sait
//! les titres hors bibliothèque) sous la page d'une personne (`fiche`). Aucune des deux ne dépend de
//! l'autre : la zone qui sait FOURNIT, la page DEMANDE (le modèle de `settings_slot`, typé).
//!
//! ```ignore
//! // Dans `init` de la zone qui sait :
//! view_slot::provide(cx, "personExternal", |person: &PersonAsk, window, cx| Some(section(person, window, cx)));
//! // Dans la page :
//! let section = view_slot::render("personExternal", &person, window, cx);
//! ```
//! Sans zone déclarée, ou des arguments d'un autre type que ceux fournis : rien — jamais une panique.
use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, App, Global, Window};

type Render<A> = Rc<dyn Fn(&A, &mut Window, &mut App) -> Option<AnyElement>>;

#[derive(Default)]
struct Slots(HashMap<&'static str, Box<dyn Any>>);

impl Global for Slots {}

/// Une zone fournit le dessin de l'emplacement `id`, pour des arguments de type `A` (la dernière
/// déclarée l'emporte).
pub fn provide<A: 'static>(
    cx: &mut App,
    id: &'static str,
    render: impl Fn(&A, &mut Window, &mut App) -> Option<AnyElement> + 'static,
) {
    let render: Render<A> = Rc::new(render);
    cx.default_global::<Slots>().0.insert(id, Box::new(render));
}

/// Le dessin de l'emplacement `id` pour ces arguments, s'il est fourni et qu'il a quelque chose à montrer.
pub fn render<A: 'static>(id: &str, args: &A, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let render = cx
        .try_global::<Slots>()?
        .0
        .get(id)?
        .downcast_ref::<Render<A>>()?
        .clone();
    render(args, window, cx)
}

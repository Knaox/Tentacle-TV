//! PRÉPARER une page avant d'y aller : ses premières demandes partent pendant qu'on vise, le clic la trouve
//! prête. Une zone dit comment se prépare sa page ; qui y mène dit quand.
//!
//! ```ignore
//! route::on_prepare(cx, "/library/:libraryId", |_, params, cx| library::prepare(&params["libraryId"], cx));
//! ligne.map(|ligne| route::aimed(ligne, "/library/abc"))  // le pointeur s'y pose, ou l'appui
//! ```
//!
//! Une préparation ne demande que ce que la page demanderait elle-même, sous les mêmes clés
//! (`engine::prefetch`) : rien de plus ne part, plus tôt seulement. Un pointeur qui TRAVERSE une ligne ne
//! prépare rien (`HOLD`).
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Div, InteractiveElement, MouseButton, SharedString, Stateful, StatefulInteractiveElement, Task};

use super::{Params, Pattern, Route, Router, current};

/// Ce qui prépare la page d'une adresse.
pub type Prepare = Rc<dyn Fn(&Route, &Params, &mut App)>;

/// Le pointeur posé depuis ce temps vise la ligne ; plus bref, il ne fait que passer.
const HOLD: Duration = Duration::from_millis(60);

thread_local! {
    /// La ligne visée, le temps de `HOLD` : une seule à la fois.
    static AIMED: RefCell<Option<Task<()>>> = const { RefCell::new(None) };
}

/// Une zone dit comment se prépare la page de ce motif (dans son `init`).
pub fn on_prepare(cx: &mut App, pattern: &str, prepare: impl Fn(&Route, &Params, &mut App) + 'static) {
    let pattern = Pattern::parse(pattern);
    let router = cx.global_mut::<Router>();
    router.prepares.retain(|(known, _)| *known != pattern);
    router.prepares.push((pattern, Rc::new(prepare)));
}

/// Prépare la page de cette adresse ; rien si l'on y est déjà, hors ligne, ou si nulle zone ne sait la
/// préparer.
pub fn prepare(address: &str, cx: &mut App) {
    let route = Route::parse(address);
    if !crate::engine::is_installed(cx) || crate::connectivity::offline(cx) || current(cx).path == route.path {
        return;
    }
    let prepares = &cx.global::<Router>().prepares;
    let found = (prepares.iter()).find_map(|(pattern, prepare)| Some((pattern.matches(&route.path)?, prepare.clone())));
    if let Some((params, prepare)) = found {
        prepare(&route, &params, cx);
    }
}

/// Une ligne qui mène à cette adresse : le pointeur posé dessus la prépare, l'appui aussitôt.
pub fn aimed(line: Stateful<Div>, address: impl Into<SharedString>) -> Stateful<Div> {
    let address = address.into();
    let pressed = address.clone();
    line.on_hover(move |hovered, _, cx| {
        let task = hovered.then(|| {
            let address = address.clone();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(HOLD).await;
                cx.update(|cx| prepare(&address, cx));
            })
        });
        AIMED.set(task);
    })
    // Une fois l'appui rendu : une préparation peut lire la fenêtre, tenue pendant l'évènement.
    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
        let pressed = pressed.clone();
        cx.defer(move |cx| prepare(&pressed, cx));
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[gpui::test]
    fn nothing_is_prepared_without_an_engine_and_the_pattern_reads_its_params(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::route::install(cx);
            let seen = Rc::new(Cell::new(0));
            let count = seen.clone();
            on_prepare(cx, "/library/:id", move |_, params, _| {
                assert_eq!(params["id"], "abc");
                count.set(count.get() + 1);
            });
            // Sans moteur (un essai de composant), viser une ligne ne fait rien.
            prepare("/library/abc", cx);
            assert_eq!(seen.get(), 0);
            let (pattern, known) = cx.global::<Router>().prepares[0].clone();
            known(
                &Route::parse("/library/abc"),
                &pattern.matches("/library/abc").unwrap(),
                cx,
            );
            assert_eq!(seen.get(), 1);
        });
    }
}

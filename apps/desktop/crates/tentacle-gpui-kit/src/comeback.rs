//! LE RETOUR : où il mène, et ce qu'une page retrouve en revenant.
//!
//! La coquille tient les gestes (le bouton en haut à gauche, Échap, ⌘[, la souris, deux doigts) et rend
//! seule sa HAUTEUR à une page qui défile par `page::scroll`. Une page dit le reste :
//!
//! ```ignore
//! comeback::name(library.name.clone(), cx);           // « ← Films » : mon nom, dès que je le connais
//! comeback::keep("tri", tri, cx);                     // un état à moi, rendu à MON retour
//! let tri = comeback::kept::<Tri>("tri", cx).unwrap_or_default();     // au constructeur
//! let quittee = comeback::left(cx);                   // l'adresse d'où l'on revient (`/media/<id>`)
//! carte.children(comeback::halo(&item.id, theme::RADIUS_LG, cx))      // l'affiche quittée se signale
//! ```
//! La carte qui porte ce halo dit aussi sa PLACE (`landing`) : la page quittée se replie dedans.
//! Un panneau qui se ferme à Échap en OBSERVANT la touche dit `comeback::escape_spent()`.
//!
//! Ce qui est gardé l'est par VISITE de l'historique : la même bibliothèque ouverte deux fois a deux
//! hauteurs et deux tris ; une visite sortie de l'historique est oubliée.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, Global, IntoElement, ParentElement, Pixels, ScrollHandle, SharedString,
    Styled, canvas, div,
};

use crate::route::{self, Route};
use crate::{arrival, page, theme};

#[derive(Default)]
struct Memory {
    names: HashMap<u64, SharedString>,
    states: HashMap<u64, HashMap<&'static str, Rc<dyn Any>>>,
    /// Les pistes qui défilent de côté : la poignée garde sa place même quand sa page n'est plus.
    tracks: HashMap<u64, HashMap<SharedString, ScrollHandle>>,
    /// L'adresse quittée par un RETOUR, et la visite où l'on est revenu.
    left: Option<(Route, u64)>,
}

impl Global for Memory {}

/// Le nom de la page affichée, tel que le bouton de retour le dira.
pub fn name(name: impl Into<SharedString>, cx: &mut App) {
    if !page::speaks() {
        return;
    }
    let (visit, name) = (route::visit_id(cx), name.into());
    if cx.default_global::<Memory>().names.get(&visit) != Some(&name) {
        cx.default_global::<Memory>().names.insert(visit, name);
    }
}

/// Le nom de la page où le retour mène ; `None` : elle ne l'a pas dit (la coquille en trouve un).
pub fn name_of(visit: u64, cx: &App) -> Option<SharedString> {
    cx.try_global::<Memory>()?.names.get(&visit).cloned()
}

/// Garde un état de la page affichée pour quand on y REVIENDRA.
pub fn keep<T: 'static>(key: &'static str, value: T, cx: &mut App) {
    if !page::speaks() {
        return;
    }
    let visit = route::visit_id(cx);
    let states = &mut cx.default_global::<Memory>().states;
    states.entry(visit).or_default().insert(key, Rc::new(value));
}

/// Ce que cette visite avait gardé ; `None` à la première arrivée.
pub fn kept<T: Clone + 'static>(key: &'static str, cx: &App) -> Option<T> {
    let visit = route::visit_id(cx);
    let value = cx.try_global::<Memory>()?.states.get(&visit)?.get(key)?;
    value.downcast_ref::<T>().cloned()
}

/// Une piste qui défile de côté (une rangée) : à dire quand ses cartes arrivent. Au retour, elle retrouve sa place, donc
/// la carte quittée la sienne. `id` : la rangée dans sa page.
pub fn track(id: &SharedString, handle: &ScrollHandle, cx: &mut App) {
    if !page::speaks() {
        return;
    }
    let visit = route::visit_id(cx);
    let tracks = cx.default_global::<Memory>().tracks.entry(visit).or_default();
    if let Some(before) = tracks.insert(id.clone(), handle.clone()) {
        handle.set_offset(before.offset());
    }
}

/// L'adresse d'où l'on vient de REVENIR ; `None` : on est arrivé en avançant.
pub fn left(cx: &App) -> Option<Route> {
    let (route, visit) = cx.try_global::<Memory>()?.left.as_ref()?;
    (*visit == route::visit_id(cx)).then(|| route.clone())
}

/// La coquille : une navigation a eu lieu. `from` : l'adresse quittée ; `back` : c'est un retour.
pub fn navigated(from: Route, back: bool, cx: &mut App) {
    let visit = route::visit_id(cx);
    let alive = route::visits(cx);
    LANDINGS.take();
    let memory = cx.default_global::<Memory>();
    memory.left = back.then_some((from, visit));
    memory.names.retain(|visit, _| alive.contains(visit));
    memory.states.retain(|visit, _| alive.contains(visit));
    memory.tracks.retain(|visit, _| alive.contains(visit));
}

thread_local! {
    /// Le bouton de retour de la coquille est à l'écran.
    static BUTTON: Cell<bool> = const { Cell::new(false) };
    /// Les cartes d'où l'on était parti, là où elles sont peintes, et leurs coins.
    static LANDINGS: RefCell<Vec<(Bounds<Pixels>, Pixels)>> = const { RefCell::new(Vec::new()) };
    /// L'Échap en cours a déjà servi (un panneau, une sélection, un aperçu qui se ferme).
    static ESCAPE: Cell<bool> = const { Cell::new(false) };
}

/// Le bouton de retour de la coquille est-il à l'écran ? Une page qui avait le sien le tait alors.
pub fn button_shown() -> bool {
    BUTTON.get()
}

/// La coquille, à chaque rendu.
pub fn set_button_shown(shown: bool) {
    BUTTON.set(shown);
}

/// À dire quand Échap vient de FERMER quelque chose sans arrêter la touche (un panneau qui l'observe,
/// un mode de sélection) : la même frappe ne ramène pas en arrière.
pub fn escape_spent() {
    ESCAPE.set(true);
}

/// Un autre panneau s'est déjà fermé à cette frappe.
pub fn escape_is_spent() -> bool {
    ESCAPE.get()
}

/// La coquille, une fois la frappe passée partout.
pub fn take_escape_spent() -> bool {
    ESCAPE.replace(false)
}

/// La carte d'où l'on était parti, là où elle est sur la page retrouvée, et ses coins. Le même titre peut y être deux
/// fois (une reprise, un ajout) : la plus proche de `near`, où l'on avait cliqué.
pub fn landing(near: Bounds<Pixels>) -> Option<(Bounds<Pixels>, Pixels)> {
    let far = |place: &Bounds<Pixels>| {
        let (from, to) = (near.center(), place.center());
        f32::from(from.x - to.x).hypot(f32::from(from.y - to.y))
    };
    LANDINGS.with_borrow(|places| {
        let nearest = places.iter().min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)));
        nearest.copied()
    })
}

/// Une carte retrouvée dit sa place ; peinte deux fois, la dernière compte.
fn lands(place: Bounds<Pixels>, radius: Pixels) {
    LANDINGS.with_borrow_mut(|places| {
        places.retain(|(known, _)| !known.intersects(&place));
        places.push((place, radius));
    });
}

/// Le halo de l'affiche quittée : 1,5 s en tout, tenu un peu plus de la moitié.
const HALO: Duration = Duration::from_millis(1500);
const HELD: f32 = 0.55;

/// Une tuile qui ouvre un titre : la page s'ouvre d'elle (`arrival::source`), et le halo quand on y revient. `item` :
/// l'identifiant du titre ; `radius` : ses coins. À poser en DERNIER enfant d'une boîte `relative()`.
pub fn halo(item: &str, radius: Pixels, cx: &App) -> Option<impl IntoElement + use<>> {
    let ring = ring(item, radius, cx);
    (!item.is_empty()).then(|| {
        div()
            .absolute()
            .inset_0()
            .child(arrival::source(item, radius))
            .children(ring)
    })
}

/// L'affiche d'où l'on revient se signale : un trait de la couleur vive qui s'éteint. Rien pour les autres cartes, rien
/// quand on n'est pas revenu. (La carte du kit : elle dit elle-même d'où elle part.)
pub(crate) fn ring(item: &str, radius: Pixels, cx: &App) -> Option<impl IntoElement + use<>> {
    let route = left(cx)?;
    let mut parts = route.path.rsplit('/');
    if item.is_empty() || !parts.any(|part| part == item) {
        return None;
    }
    let visit = route::visit_id(cx);
    let generation = route::generation(cx);
    let ring = div()
        .absolute()
        .inset_0()
        .rounded(radius)
        .border_3()
        .border_color(theme::palette().accent);
    let ring = ring.with_animation(
        gpui::ElementId::Name(format!("comeback-{visit}-{generation}").into()),
        Animation::new(HALO),
        |ring, t| ring.opacity(1.0 - ((t - HELD) / (1.0 - HELD)).clamp(0.0, 1.0)),
    );
    let place = canvas(move |bounds, _, _| lands(bounds, radius), |_, (), _, _| {});
    Some(
        div()
            .absolute()
            .inset_0()
            .child(place.absolute().size_full())
            .child(ring),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_page_finds_its_state_when_one_comes_back_and_only_then(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            route::install(cx);
            route::navigate("/library/a", cx);
            name("Films", cx);
            keep("tri", 3_u8, cx);
            let library = route::visit_id(cx);
            route::navigate("/media/42", cx);
            navigated(Route::parse("/library/a"), false, cx);
            assert_eq!(kept::<u8>("tri", cx), None);
            assert_eq!(name_of(library, cx), Some("Films".into()));
            assert!(left(cx).is_none());
            assert!(route::back(cx));
            navigated(Route::parse("/media/42"), true, cx);
            assert_eq!(kept::<u8>("tri", cx), Some(3));
            assert!(ring("42", gpui::px(8.0), cx).is_some());
            assert!(ring("43", gpui::px(8.0), cx).is_none() && halo("", gpui::px(8.0), cx).is_none());
            // Une piste retrouve sa place, même par une poignée neuve.
            let (before, after) = (ScrollHandle::new(), ScrollHandle::new());
            track(&"r".into(), &before, cx);
            before.set_offset(gpui::point(gpui::px(-300.0), gpui::px(0.0)));
            track(&"r".into(), &after, cx);
            assert_eq!(after.offset().x, gpui::px(-300.0));
            // Une nouvelle visite de la même bibliothèque repart de zéro, et l'ancienne branche s'oublie.
            route::navigate("/library/b", cx);
            navigated(Route::parse("/library/a"), false, cx);
            assert!(kept::<u8>("tri", cx).is_none() && left(cx).is_none());
        });
    }
}

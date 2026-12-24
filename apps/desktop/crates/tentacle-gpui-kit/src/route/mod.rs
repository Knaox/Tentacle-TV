//! Les ROUTES du bureau : les CHEMINS du web (`/`, `/library/:libraryId`, `/settings/*`…), une
//! table que chaque zone remplit, et la navigation (historique, retour, défilement restauré).
//!
//! ```ignore
//! // Dans `init` d'une zone : le motif du web, et la page qu'il ouvre.
//! route::register(cx, "/library/:libraryId", |route, params, window, cx| {
//!     let id = params["libraryId"].clone();
//!     cx.new(|cx| LibraryPage::new(id, window, cx)).into()
//! });
//! // Depuis un écran :
//! route::navigate("/library/abc?sort=name", cx);
//! route::back(cx);
//! ```
//!
//! Une GARDE redirige avant qu'une page ne naisse (sans session → la connexion) :
//!
//! ```ignore
//! route::add_guard(cx, |route, cx| match session::status(cx) {
//!     SessionStatus::SignedOut if route.path != "/login" => Some(Route::parse("/login")),
//!     SessionStatus::SignedIn(_) if route.path == "/login" => Some(Route::parse("/")),
//!     _ => None,
//! });
//! ```
//!
//! La coquille observe le routeur et monte la page ; une page ne sait rien de la coquille.

mod address;
mod guards;
mod keys;
pub mod legacy;
mod pattern;
mod place;
mod prepare;
mod press;

use std::rc::Rc;
use std::time::Instant;

use gpui::{AnyView, App, Context, Global, Subscription, Window};

pub use address::Route;
pub use guards::{add_guard, apply_guards};
pub use keys::{PLAYER_GROUP, group_key, is_another_page, section_key};
pub use pattern::{Params, Pattern};
pub use place::{keep_in_place, navigate_without_exit, replace_without_exit, stays_in_place, take_no_exit};
pub use prepare::{Prepare, aimed, on_prepare, prepare};
pub use press::{leads, on_press};

/// Ce que la coquille pose autour d'une page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Chrome {
    /// À droite de la COLONNE : toute page de l'app, fiches et personnes comprises.
    #[default]
    Shell,
    /// Seule dans la fenêtre : la connexion, « Qui regarde ? », Octave tant qu'il a sa propre barre.
    Bare,
    /// La SCÈNE du lecteur : la coquille ne peint RIEN (ni fond, ni bandeau, ni barre) — la vidéo
    /// vit SOUS la fenêtre et ne paraît que là où rien n'est peint.
    Stage,
}

/// Ce qui fabrique la page d'une route.
pub type PageFactory = Rc<dyn Fn(&Route, &Params, &mut Window, &mut App) -> AnyView>;

/// Une garde : l'adresse où aller à la place de celle-ci, ou `None` pour la laisser passer.
pub type Guard = Rc<dyn Fn(&Route, &App) -> Option<Route>>;

/// Une entrée de l'historique : son adresse et son numéro (la coquille y attache le défilement
/// qu'on y a laissé, pour le rendre au retour).
#[derive(Clone, Debug)]
struct Visit {
    route: Route,
    id: u64,
}

struct Router {
    table: Vec<(Pattern, Chrome, PageFactory)>,
    /// Les motifs dont la page RESTE d'une adresse à l'autre (`keep_in_place`).
    kept: Vec<Pattern>,
    guards: Vec<Guard>,
    /// Comment se prépare la page de chaque motif (`prepare.rs`).
    prepares: Vec<(Pattern, Prepare)>,
    history: Vec<Visit>,
    index: usize,
    /// Monte à chaque navigation : la coquille sait qu'il faut une page neuve.
    generation: u64,
    next_visit: u64,
    /// L'instant de la dernière navigation (la mesure de l'instantané : clic → arrivée).
    navigated_at: Option<Instant>,
    /// La dernière navigation part SANS sortie (`place.rs`).
    no_exit: bool,
}

impl Global for Router {}

pub fn install(cx: &mut App) {
    let home = Visit {
        route: Route::parse("/"),
        id: 0,
    };
    cx.set_global(Router {
        table: Vec::new(),
        kept: Vec::new(),
        guards: Vec::new(),
        prepares: Vec::new(),
        history: vec![home],
        index: 0,
        generation: 0,
        next_visit: 1,
        navigated_at: None,
        no_exit: false,
    });
}

/// Enregistre la page d'un motif (le chemin du web), à droite de la colonne. Un motif déjà posé
/// est remplacé.
pub fn register(
    cx: &mut App,
    pattern: &str,
    factory: impl Fn(&Route, &Params, &mut Window, &mut App) -> AnyView + 'static,
) {
    register_with(cx, pattern, Chrome::Shell, factory);
}

/// Comme `register`, en disant l'habillage (`Chrome::Bare` : une page hors de la coquille).
pub fn register_with(
    cx: &mut App,
    pattern: &str,
    chrome: Chrome,
    factory: impl Fn(&Route, &Params, &mut Window, &mut App) -> AnyView + 'static,
) {
    let pattern = Pattern::parse(pattern);
    let router = cx.global_mut::<Router>();
    router.table.retain(|(known, _, _)| *known != pattern);
    router.table.push((pattern, chrome, Rc::new(factory)));
    router
        .table
        .sort_by_key(|(pattern, _, _)| std::cmp::Reverse(pattern.rank()));
}

/// La vue se réveille à chaque navigation (garder l'abonnement : il tombe avec la vue).
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<Router>(move |view, cx| on_change(view, cx))
}

/// L'adresse courante.
pub fn current(cx: &App) -> Route {
    let router = cx.global::<Router>();
    router.history[router.index].route.clone()
}

/// Le numéro de la navigation courante (il change à chaque `navigate`, `back`, `forward`).
pub fn generation(cx: &App) -> u64 {
    cx.global::<Router>().generation
}

/// L'instant de la dernière navigation (`navigate`, `replace`, `back`, `forward`).
pub fn navigated_at(cx: &App) -> Option<Instant> {
    cx.global::<Router>().navigated_at
}

/// Va à cette adresse (une entrée de plus dans l'historique). La même adresse : rien.
pub fn navigate(route: impl Into<Route>, cx: &mut App) {
    let route = route.into();
    let router = cx.global_mut::<Router>();
    if router.history[router.index].route == route {
        return;
    }
    router.history.truncate(router.index + 1);
    let id = router.next_visit;
    router.next_visit += 1;
    router.history.push(Visit { route, id });
    router.index += 1;
    router.generation += 1;
    router.navigated_at = Some(Instant::now());
}

/// Remplace l'adresse courante (une redirection : pas d'entrée de plus).
pub fn replace(route: impl Into<Route>, cx: &mut App) {
    let router = cx.global_mut::<Router>();
    let (index, id) = (router.index, router.next_visit);
    router.next_visit += 1;
    router.history[index] = Visit {
        route: route.into(),
        id,
    };
    router.generation += 1;
    router.navigated_at = Some(Instant::now());
}

pub fn can_go_back(cx: &App) -> bool {
    cx.global::<Router>().index > 0
}

pub fn can_go_forward(cx: &App) -> bool {
    let router = cx.global::<Router>();
    router.index + 1 < router.history.len()
}

/// Revient à l'adresse d'avant ; faux s'il n'y en a pas.
pub fn back(cx: &mut App) -> bool {
    if !can_go_back(cx) {
        return false;
    }
    let router = cx.global_mut::<Router>();
    router.index -= 1;
    router.generation += 1;
    router.navigated_at = Some(Instant::now());
    true
}

pub fn forward(cx: &mut App) -> bool {
    if !can_go_forward(cx) {
        return false;
    }
    let router = cx.global_mut::<Router>();
    router.index += 1;
    router.generation += 1;
    router.navigated_at = Some(Instant::now());
    true
}

/// Le numéro de la visite courante : le même quand on REVIENT à une entrée de l'historique
/// (la coquille lui rend son défilement), neuf pour une adresse où l'on arrive.
pub fn visit_id(cx: &App) -> u64 {
    let router = cx.global::<Router>();
    router.history[router.index].id
}

/// Les visites encore dans l'historique (ce que `comeback` garde pour elles).
pub fn visits(cx: &App) -> Vec<u64> {
    cx.global::<Router>().history.iter().map(|visit| visit.id).collect()
}

/// Où mène le retour : l'adresse d'avant, et sa visite.
pub fn previous(cx: &App) -> Option<(Route, u64)> {
    let router = cx.global::<Router>();
    let visit = router.history.get(router.index.checked_sub(1)?)?;
    Some((visit.route.clone(), visit.id))
}

/// Les adresses de l'historique, de la courante à la plus ancienne (la section d'où l'on vient).
pub fn trail(cx: &App) -> impl Iterator<Item = &Route> {
    let router = cx.global::<Router>();
    router.history[..=router.index].iter().rev().map(|visit| &visit.route)
}

fn matched(cx: &App) -> Option<(Params, Chrome, PageFactory)> {
    let route = current(cx);
    cx.global::<Router>()
        .table
        .iter()
        .find_map(|(pattern, chrome, factory)| {
            pattern
                .matches(&route.path)
                .map(|params| (params, *chrome, factory.clone()))
        })
}

/// L'habillage de l'adresse courante ; une adresse INCONNUE est seule dans la fenêtre — la page
/// introuvable de la référence n'a pas de barre du haut (`NotFound.tsx`).
pub fn chrome(cx: &App) -> Chrome {
    matched(cx).map_or(Chrome::Bare, |(_, chrome, _)| chrome)
}

/// La page de l'adresse courante, d'après la table ; `None` : aucune zone ne la connaît.
pub fn build_page(window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let route = current(cx);
    let (params, _, factory) = matched(cx)?;
    Some(factory(&route, &params, window, cx))
}

/// Une zone a-t-elle posé une page pour ce chemin ?
pub fn knows(path: &str, cx: &App) -> bool {
    cx.global::<Router>()
        .table
        .iter()
        .any(|(pattern, _, _)| pattern.matches(path).is_some())
}

/// Les motifs posés (le canal de banc, le guide).
pub fn registered(cx: &App) -> usize {
    cx.global::<Router>().table.len()
}

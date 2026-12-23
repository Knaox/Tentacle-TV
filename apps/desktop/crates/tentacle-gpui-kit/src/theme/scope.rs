//! LES PORTÉES de couleurs : ce qui se dessine sous l'une d'elles lit SA palette par les mêmes
//! `theme::palette()`, `theme::cta_brand_gradient()` — composants du kit compris.
//!
//! ```ignore
//! theme::scoped(Scope::Frame, colonne)          // le cadre garde le thème, quel que soit le film
//! theme::scoped(Scope::Video, commandes)        // sur la vidéo : du graphite, jamais du violet
//! theme::scoped(Scope::Film(peau), carte)       // une carte est le territoire de SON film
//! ```
//! La portée tient pendant les TROIS temps de l'enfant (mise en page, placement, peinture), vues en
//! cache et listes paresseuses comprises. ⚠️ Un `deferred(…)` (un menu) se dessine APRÈS l'arbre,
//! donc hors d'elle : il prend les couleurs de la page. ⚠️ Une vue mise en cache ne se redessine pas
//! parce que la peau de sa portée change : la prévenir (`cx.notify()`).
use std::cell::RefCell;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Window,
};

use super::dress::{self, Dress, Look};
use super::live;
use super::skin::Skin;

/// Une portée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scope {
    /// Le cadre de l'app : la colonne.
    Frame,
    /// Ce qui se pose sur une vidéo : toujours sombre, toujours neutre.
    Video,
    /// Le territoire d'un film (sa carte), au dosage choisi par l'utilisateur.
    Film(Skin),
}

/// Les habits des films récemment dessinés : une page de cartes n'en recalcule aucun.
const KEPT: usize = 48;
type Kept = Vec<([Option<Skin>; 2], super::FilmMode, Arc<Dress>)>;

thread_local! {
    static FILMS: RefCell<Kept> = const { RefCell::new(Vec::new()) };
}

fn film_dress(film: Skin) -> Arc<Dress> {
    let (theme, mode) = (live::theme(), live::film_mode());
    let key = [Some(theme), Some(film)];
    FILMS.with_borrow_mut(|kept| {
        if let Some(at) = kept.iter().position(|(known, how, _)| *known == key && *how == mode) {
            // La plus récente à la fin : c'est la plus ancienne qui part.
            let hit = kept.remove(at);
            let dress = hit.2.clone();
            kept.push(hit);
            return dress;
        }
        let dress = Arc::new(Dress::new(Look::page(theme, Some(film), mode)));
        kept.push((key, mode, dress.clone()));
        if kept.len() > KEPT {
            kept.remove(0);
        }
        dress
    })
}

fn dress_of(scope: Scope) -> Arc<Dress> {
    match scope {
        Scope::Frame => dress::worn().frame.clone(),
        Scope::Video => dress::worn().video(),
        Scope::Film(film) => film_dress(film),
    }
}

/// Exécute `run` dans une portée : pour un calcul de couleurs, pas pour construire un élément (ses
/// composants se rendent plus tard : `scoped`).
pub fn in_scope<R>(scope: Scope, run: impl FnOnce() -> R) -> R {
    dress::within(dress_of(scope), run)
}

/// L'enfant et toute sa descendance dans cette portée. `child` se construit DEDANS.
pub fn scoped<E: IntoElement>(scope: Scope, child: impl FnOnce() -> E) -> Scoped {
    Scoped::around(Around::Colors(scope), child)
}

/// Une page QUITTÉE, dessinée encore le temps de sa sortie : elle ne dit plus rien de l'app
/// (`page::speaks`) — ni son film, ni son nom. La coquille l'enveloppe.
pub fn silent<E: IntoElement>(child: impl FnOnce() -> E) -> Scoped {
    Scoped::around(Around::Silence, child)
}

/// Ce qui entoure les trois temps d'un enfant.
#[derive(Clone, Copy)]
enum Around {
    Colors(Scope),
    Silence,
}

impl Around {
    fn run<R>(self, run: impl FnOnce() -> R) -> R {
        match self {
            Self::Colors(scope) => in_scope(scope, run),
            Self::Silence => crate::page::in_silence(run),
        }
    }
}

pub struct Scoped {
    around: Around,
    child: AnyElement,
}

impl Scoped {
    fn around<E: IntoElement>(around: Around, child: impl FnOnce() -> E) -> Self {
        Self {
            around,
            child: around.run(|| child().into_any_element()),
        }
    }
}

impl IntoElement for Scoped {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Scoped {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let child = &mut self.child;
        (self.around.run(|| child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let child = &mut self.child;
        self.around.run(|| {
            child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = &mut self.child;
        self.around.run(|| child.paint(window, cx));
    }
}

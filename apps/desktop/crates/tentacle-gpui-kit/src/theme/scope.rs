//! LES PORTÉES de couleurs : ce qui se dessine sous l'une d'elles lit SA palette par les mêmes
//! `theme::palette()`, `theme::cta_brand_gradient()` — composants du kit compris.
//!
//! ```ignore
//! theme::scoped(Scope::Frame, colonne)          // le cadre garde le thème, quel que soit le film
//! theme::scoped(Scope::Video, commandes)        // sur la vidéo : du graphite, jamais du violet
//! theme::scoped(Scope::Film(peau), carte)       // une carte est le territoire de SON film
//! theme::scoped(Scope::Dark, scène)             // la page, sombre même en clair : la scène d'un film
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
use crate::page;

/// Une portée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scope {
    /// La PAGE, d'où qu'on la demande : un menu flottant se CONSTRUIT dans la portée de son bouton (la colonne),
    /// alors qu'il se pose sur la page.
    Page,
    /// Le cadre de l'app : la colonne.
    Frame,
    /// Ce qui se pose sur une vidéo : toujours sombre, toujours neutre.
    Video,
    /// Le territoire d'un film (sa carte), au dosage choisi par l'utilisateur. Dans une portée sombre, il
    /// l'est aussi.
    Film(Skin),
    /// La PAGE, telle qu'en mode sombre, même quand l'app est en clair : la scène d'un film. Elle suit le
    /// passage des couleurs comme la page.
    Dark,
}

/// Les habits des films récemment dessinés : une page de cartes n'en recalcule aucun. Une grille en construit une
/// centaine sur un grand écran, toujours dans le même ordre : une place de moins qu'il n'en faut, et le plus ancien,
/// qui part, est chaque fois le prochain demandé — tout se recalculait (12 % du processeur d'un défilement en 4K).
const KEPT: usize = 192;
type Kept = Vec<([Option<Skin>; 2], super::FilmMode, bool, Arc<Dress>)>;

thread_local! {
    static FILMS: RefCell<Kept> = const { RefCell::new(Vec::new()) };
}

fn film_dress(film: Skin) -> Arc<Dress> {
    let (theme, mode) = (live::theme(), live::film_mode());
    let dark = dress::with(|around| around.always_dark);
    let key = [Some(theme), Some(film)];
    FILMS.with_borrow_mut(|kept| {
        if let Some(at) = kept
            .iter()
            .position(|(known, how, dim, _)| *known == key && *how == mode && *dim == dark)
        {
            // La plus récente à la fin : c'est la plus ancienne qui part.
            let hit = kept.remove(at);
            let dress = hit.3.clone();
            kept.push(hit);
            return dress;
        }
        let dress = Dress::new(Look::page(theme, Some(film), mode));
        let dress = Arc::new(if dark { dress.darkened() } else { dress });
        kept.push((key, mode, dark, dress.clone()));
        if kept.len() > KEPT {
            kept.remove(0);
        }
        dress
    })
}

fn dress_of(scope: Scope) -> Arc<Dress> {
    match scope {
        Scope::Page => dress::worn().page.clone(),
        Scope::Frame => dress::worn().frame.clone(),
        Scope::Video => dress::worn().video(),
        Scope::Film(film) => film_dress(film),
        Scope::Dark => dress::worn().dark(),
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
/// (`page::speaks`) — ni son film, ni son nom —, et garde SA place (`place`, `bleeds` : passait-elle sous
/// la colonne ?), pas celle de la page qui arrive. La coquille l'enveloppe.
pub fn silent<E: IntoElement>(place: page::Place, bleeds: bool, child: impl FnOnce() -> E) -> Scoped {
    Scoped::around(Around::Silence(place, bleeds), child)
}

/// Ce qui entoure les trois temps d'un enfant.
#[derive(Clone, Copy)]
enum Around {
    Colors(Scope),
    Silence(page::Place, bool),
}

impl Around {
    fn run<R>(self, run: impl FnOnce() -> R) -> R {
        match self {
            Self::Colors(scope) => in_scope(scope, run),
            Self::Silence(place, bleeds) => page::in_silence(place, bleeds, run),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ThemeMode, palette_of, reads_light};

    const FILM: Skin = Skin::new(208.0, 0.062, 32.0, 0.165, 0.72);

    /// Le menu du compte : bâti par la colonne, posé sur la page.
    #[test]
    fn a_menu_built_in_the_frame_can_still_ask_for_the_page() {
        let page = palette_of(ThemeMode::Dark).surface_0;
        in_scope(Scope::Film(FILM), || {
            assert_ne!(palette_of(ThemeMode::Dark).surface_0, page);
            in_scope(Scope::Page, || assert_eq!(palette_of(ThemeMode::Dark).surface_0, page));
        });
    }

    #[test]
    fn a_dark_scope_is_the_page_in_the_dark_and_so_is_what_it_holds() {
        let page = palette_of(ThemeMode::Dark).surface_0;
        in_scope(Scope::Dark, || {
            for mode in [ThemeMode::Dark, ThemeMode::Light] {
                assert_eq!(palette_of(mode).surface_0, page);
            }
            // La carte d'un film posée dans la scène.
            in_scope(Scope::Film(FILM), || {
                let ground = |mode| palette_of(mode).surface_0;
                assert_eq!(ground(ThemeMode::Light), ground(ThemeMode::Dark));
                assert!(!reads_light());
            });
        });
        // Hors de la scène, la même carte suit l'app.
        in_scope(Scope::Film(FILM), || {
            assert!(palette_of(ThemeMode::Light).surface_0.g > 0.5);
        });
    }
}

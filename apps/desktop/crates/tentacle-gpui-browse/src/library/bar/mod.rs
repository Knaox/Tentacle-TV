//! LA BARRE D'OUTILS d'une grille : recherche, tri et sens, visionnage, favoris, genres, années, note,
//! plateformes, nombre de résultats. Une ENTITÉ réutilisable
//! (`besoins/parcourir.md`, de `maliste` : Ma liste et Mes favoris prennent le MÊME panneau,
//! `CollectionToolbarPanel`) : elle tient l'état (`LibraryBrowseState`), fait avancer chaque geste
//! par le moteur (`browse.apply`) et ÉMET l'état suivant (`BrowseBarChanged`) ; la page hôte
//! fournit ce que la barre montre (genres, plateformes, nombre) et ses deux emplacements :
//! `segment` (en tête, une liste) et `actions` (à droite).
mod active;
pub(crate) mod anchor;
mod filters;
mod menus;
pub(crate) mod toolbar;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, IntoElement, Pixels, Render, Subscription, Task, Window,
    prelude::*,
};
use gpui_base::input::{InputEvent, InputState};
use tentacle_client::{LibraryBrowseGesture, LibraryBrowseState, LibraryFacet, PlatformOption};
use tentacle_gpui_kit::{engine, i18n};

use super::sort::{LIBRARY_SORTS, SortChoice};
use crate::ask;

/// La frappe se pose avant de chercher (`useDebouncedValue`, 300 ms).
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);

/// Le menu ouvert de la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenMenu {
    Genres,
    Year,
    Rating,
    Platforms,
}

/// Ce que la barre montre (`showStatus`, `showFavorite` de `LibraryFilterBar`).
#[derive(Clone, Copy, Debug)]
pub struct BarOptions {
    /// Le visionnage (Tous / Non vus / En cours) — pas sur Ma liste ni Mes favoris.
    pub show_status: bool,
    /// La pastille des favoris — pas sur Mes favoris.
    pub show_favorite: bool,
    pub sorts: &'static [SortChoice],
    /// Les tris en tête de la rangée (une bibliothèque) ; sinon dans le tiroir (une liste, qui y met ses étapes).
    pub sorts_lead: bool,
}

impl Default for BarOptions {
    fn default() -> Self {
        Self {
            show_status: true,
            show_favorite: true,
            sorts: &LIBRARY_SORTS,
            sorts_lead: true,
        }
    }
}

/// Un emplacement rempli par la page hôte, redessiné avec la barre.
pub type Slot = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// L'état a avancé : la page hôte redemande sa grille.
#[derive(Clone, Debug)]
pub struct BrowseBarChanged(pub LibraryBrowseState);

pub struct BrowseBar {
    state: LibraryBrowseState,
    options: BarOptions,
    search: Entity<InputState>,
    /// L'invite posée dans le champ de recherche.
    invite: String,
    debounce: Option<Task<()>>,
    open_menu: Option<OpenMenu>,
    /// Le tiroir des filtres ; la loupe ouverte en champ.
    drawer_open: bool,
    searching: bool,
    genres: Vec<LibraryFacet>,
    /// Les plateformes du menu (`PLATFORMS`), servies avec chaque page de cartes.
    platforms: Vec<PlatformOption>,
    total: i64,
    /// Un filtre est posé (`hasActiveFilters` du moteur) : le nombre dit « résultats », la rangée
    /// des filtres posés paraît.
    narrowed: bool,
    /// La recherche du menu des genres (une centaine de genres dans une bibliothèque d'animés).
    genre_search: Entity<InputState>,
    year_from: Entity<InputState>,
    year_to: Entity<InputState>,
    /// Le cadre du curseur de note (relevé à chaque image), le glissé en cours, la note suivie.
    rating_bounds: Rc<Cell<Bounds<Pixels>>>,
    rating_dragging: bool,
    rating_draft: Option<Option<f64>>,
    /// Le cadre de chaque pastille à menu (son panneau s'y ancre), dans l'ordre d'`OpenMenu`.
    anchors: [Rc<Cell<Bounds<Pixels>>>; 4],
    segment: Option<Slot>,
    /// Dans le tiroir, en tête (Ma liste : le type ; Mes favoris : le regroupement).
    drawer_slot: Option<Slot>,
    actions: Option<Slot>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<BrowseBarChanged> for BrowseBar {}

impl BrowseBar {
    pub fn new(options: BarOptions, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx));
        let field = |key: &str, window: &mut Window, cx: &mut Context<Self>| {
            let placeholder = i18n::tr(key);
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let (year_from, year_to) = (field("common:yearFrom", window, cx), field("common:yearTo", window, cx));
        let genre_search = field("common:genres", window, cx);
        let typed = |from: bool| {
            move |bar: &mut Self, _: Entity<InputState>, event: &InputEvent, cx: &mut Context<Self>| {
                if matches!(event, InputEvent::Change) {
                    bar.year_typed(from, cx);
                }
            }
        };
        let mut subscriptions = vec![
            cx.subscribe(&search, |bar: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    bar.search_changed(cx);
                }
            }),
            cx.subscribe(&year_from, typed(true)),
            cx.subscribe(&year_to, typed(false)),
            cx.subscribe(&genre_search, |_, _, _: &InputEvent, cx| cx.notify()),
        ];
        // Échap ferme le panneau ouvert d'une pastille : il n'a pas le focus, la touche s'écoute en amont.
        let bar = cx.entity().downgrade();
        subscriptions.push(App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" && bar.update(cx, Self::dismiss_menu).unwrap_or(false) {
                tentacle_gpui_kit::comeback::escape_spent();
            }
        }));
        Self {
            state: LibraryBrowseState::default(),
            options,
            search,
            invite: String::new(),
            debounce: None,
            open_menu: None,
            drawer_open: false,
            searching: false,
            genres: Vec::new(),
            platforms: Vec::new(),
            total: 0,
            narrowed: false,
            genre_search,
            year_from,
            year_to,
            rating_bounds: Rc::new(Cell::new(Bounds::default())),
            rating_dragging: false,
            rating_draft: None,
            anchors: Default::default(),
            segment: None,
            drawer_slot: None,
            actions: None,
            _subscriptions: subscriptions,
        }
    }

    /// Un état posé du DEHORS (l'adresse de la page) : le champ de recherche le montre ; rien n'est
    /// émis — la page hôte le connaît déjà.
    pub fn set_state(&mut self, state: LibraryBrowseState, window: &mut Window, cx: &mut Context<Self>) {
        if state.search != self.search.read(cx).value().as_ref() {
            let value = state.search.clone();
            self.search.update(cx, |search, cx| search.set_value(value, window, cx));
        }
        self.state = state;
        // La frappe simulée ne relance rien : l'état est déjà le bon.
        self.debounce = None;
        self.refresh_narrowed(cx);
        cx.notify();
    }

    /// `hasActiveFilters` : le moteur compte ce qui est posé (la recherche n'en est pas).
    fn refresh_narrowed(&mut self, cx: &mut Context<Self>) {
        let (client, state) = (engine::client(cx), self.state.clone());
        cx.spawn(async move |bar, cx| {
            let Ok(narrowed) = ask::browse_narrowed(&client, state.clone()).await else {
                return;
            };
            let _ = bar.update(cx, |bar, cx| {
                if bar.state == state && bar.narrowed != narrowed {
                    bar.narrowed = narrowed;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Les genres du menu (une bibliothèque : ses genres ; une liste : `CollectionGenre`, Id = nom).
    pub fn set_genres(&mut self, genres: Vec<LibraryFacet>, cx: &mut Context<Self>) {
        if self.genres != genres {
            self.genres = genres;
            cx.notify();
        }
    }

    pub fn set_platforms(&mut self, platforms: Vec<PlatformOption>, cx: &mut Context<Self>) {
        if self.platforms != platforms {
            self.platforms = platforms;
            cx.notify();
        }
    }

    /// Le nombre de titres, dit à côté du tri.
    pub fn set_total(&mut self, total: i64, cx: &mut Context<Self>) {
        if self.total != total {
            self.total = total;
            cx.notify();
        }
    }

    /// L'invite du champ (« Rechercher dans Films… ») : suit le nom et la langue.
    pub fn set_invite(&mut self, invite: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.invite != invite {
            self.invite = invite.clone();
            self.search
                .update(cx, |search, cx| search.set_placeholder(invite, window, cx));
        }
    }

    /// En tête de la rangée (Ma liste : les étapes et le type ; Mes favoris : le regroupement).
    pub fn set_segment(&mut self, slot: Option<Slot>, cx: &mut Context<Self>) {
        self.segment = slot;
        cx.notify();
    }

    pub fn set_drawer(&mut self, slot: Option<Slot>, cx: &mut Context<Self>) {
        self.drawer_slot = slot;
        cx.notify();
    }

    /// À droite (sélectionner, grille ou liste).
    pub fn set_actions(&mut self, slot: Option<Slot>, cx: &mut Context<Self>) {
        self.actions = slot;
        cx.notify();
    }

    /// Le cadre relevé d'une pastille à menu.
    pub(super) fn anchor(&self, which: OpenMenu) -> Rc<Cell<Bounds<Pixels>>> {
        self.anchors[which as usize].clone()
    }

    /// Des gestes, enchaînés : le moteur rend l'état suivant, la barre l'émet.
    pub fn apply(&mut self, gestures: Vec<LibraryBrowseGesture>, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let mut state = self.state.clone();
        // « Tout effacer » lève les filtres, pas le tri choisi pour cette bibliothèque.
        let sorted = (state.sort_by.clone(), state.sort_order.clone());
        let resets = self.options.sorts_lead && gestures.iter().any(|g| matches!(g, LibraryBrowseGesture::Reset));
        cx.notify();
        cx.spawn(async move |bar, cx| {
            for gesture in gestures {
                match ask::browse_apply(&client, state.clone(), gesture).await {
                    Ok(next) => state = next,
                    Err(_) => return,
                }
            }
            if resets {
                (state.sort_by, state.sort_order) = sorted;
            }
            let _ = bar.update(cx, |bar, cx| {
                if bar.state != state {
                    bar.state = state.clone();
                    bar.refresh_narrowed(cx);
                    cx.emit(BrowseBarChanged(state));
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Recherche ET filtres retirés (« Effacer la recherche et les filtres ») : le champ se vide.
    pub fn reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_value("", window, cx));
        self.debounce = None;
        self.apply(
            vec![
                LibraryBrowseGesture::Reset,
                LibraryBrowseGesture::SetSearch { value: String::new() },
            ],
            cx,
        );
    }

    /// La frappe dans la recherche : posée 300 ms, elle devient un geste.
    fn search_changed(&mut self, cx: &mut Context<Self>) {
        let value = self.search.read(cx).value().to_string();
        self.debounce = Some(cx.spawn(async move |bar, cx| {
            cx.background_executor().timer(SEARCH_DEBOUNCE).await;
            let _ = bar.update(cx, |bar, cx| {
                if bar.state.search != value {
                    bar.apply(vec![LibraryBrowseGesture::SetSearch { value }], cx);
                }
            });
        }));
    }
}

impl Render for BrowseBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.toolbar(window, cx)
    }
}

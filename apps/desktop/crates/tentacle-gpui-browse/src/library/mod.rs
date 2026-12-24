//! UNE BIBLIOTHÈQUE (`/library/:libraryId`) : son nom en très grand et ses nombres, « Au hasard », ses tris en
//! puces, le spectre de ses couleurs, puis sa grille d'affiches, fenêtrée. Tout vient du moteur : l'état de
//! la barre (`browse.apply`), les pages de cartes (`browseCards`), les nombres, les genres ; la couleur se
//! range ici (`arrange.rs`).
mod arrange;
mod bands;
pub mod bar;
mod deletion_host;
mod empty;
pub(crate) mod flock;
pub(crate) mod grid;
pub(crate) mod heading;
mod load;
mod memory;
mod pick;
mod pick_stage;
mod prepare;
mod rest;
mod series;
pub(crate) mod sort;
mod spectrum;
mod stage;
pub(crate) mod tint;
mod view;
pub(crate) use view::skeletons;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Context, Entity, Subscription, Window, prelude::*};
use tentacle_client::{LibraryBrowseState, LibraryEntry, LibraryFacet};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::motion::flow::Flow;
use tentacle_gpui_kit::theme::film;
use tentacle_gpui_kit::{comeback, i18n, page, session};

use crate::ask;
use crate::deletion::DeletionOps;
use bar::{BarOptions, BrowseBar, BrowseBarChanged};
pub(crate) use prepare::prepare;
pub(crate) use stage::length;

/// La fraîcheur des données d'en-tête (noms, nombres, genres).
const FRESH: Duration = Duration::from_secs(60);
/// Où la barre se garde pour le retour (`comeback`).
const KEPT: &str = "library.bar";

pub struct LibraryPage {
    id: String,
    libraries: Resource<Vec<LibraryEntry>>,
    counts: Resource<Option<[u32; 4]>>,
    genres: Resource<Vec<LibraryFacet>>,
    /// Une bibliothèque de séries : la série en cours (`series.rs`), demandée une fois sa sorte connue.
    series: Option<Resource<Option<series::SeriesNow>>>,
    /// « Au hasard » (`pick.rs`).
    pick: pick::Pick,
    /// Ce qui s'ouvre ou se ferme en tête fait glisser la suite.
    flow: Flow,
    state: LibraryBrowseState,
    /// L'état de la barre dont la grille MONTRÉE est la réponse.
    shown_state: LibraryBrowseState,
    platforms: Vec<tentacle_client::PlatformOption>,
    /// Le compte dont la grille montrée est la bibliothèque.
    account: Option<String>,
    /// La barre d'outils (`bar::BrowseBar`) : c'est elle qui fait avancer l'état par le moteur.
    bar: Entity<BrowseBar>,
    /// Où en est la première page de l'état courant.
    first: Loadable<()>,
    /// Les titres dans l'ordre du serveur ; `shelf` : l'ordre de l'écran, et le spectre qui le dit.
    cards: Vec<Entity<TitleCard>>,
    shelf: arrange::Shelf,
    /// L'ordre change : les affiches volent à leur place.
    flock: flock::Flock,
    spectrum: Entity<spectrum::Spectrum>,
    /// La page prend la couleur de l'affiche visée.
    tint: tint::Tint,
    /// Le début de la page suivante ; `None` : la grille est entière.
    next: Option<i64>,
    total: i64,
    loading_more: bool,
    /// Chaque changement d'état en ouvre une nouvelle : une réponse d'avant ne vaut plus.
    generation: u64,
    pane: Pane,
    /// Où commence la grille dans la page (relevé à chaque image) : les rangées à monter en dépendent.
    grid_top: Rc<Cell<f32>>,
    /// Supprimer des titres : le mode sélection (`deletion`).
    deletion: crate::deletion::Deletion,
    /// Ce que les extensions trouvent hors bibliothèque pour la recherche en cours (`LibraryExternalResults`).
    external: Entity<crate::search::external::ExternalResults>,
    _bar: Subscription,
    /// Échap referme d'abord « Au hasard ».
    _keys: Subscription,
    _spectrum: Subscription,
    _session: Subscription,
}

impl LibraryPage {
    pub fn new(id: String, query: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let bar = cx.new(|cx| BrowseBar::new(BarOptions::default(), window, cx));
        // La grille se garde pour le retour.
        cx.on_release(|page: &mut Self, cx| page.keep_grid(cx)).detach();
        let kept = comeback::kept::<LibraryBrowseState>(KEPT, cx).filter(|_| query.is_empty());
        let state = kept.unwrap_or_else(|| sort::arrival(&id, cx));
        let (for_counts, for_genres) = (id.clone(), id.clone());
        let deletion = crate::deletion::Deletion::new(Some(id.clone()), cx);
        let spectrum = cx.new(|cx| spectrum::Spectrum::new(sort::by_color(&state), cx));
        let mut page = Self {
            libraries: Resource::cached(
                cx,
                prepare::libraries_key(),
                FRESH,
                |page: &mut Self| &mut page.libraries,
                ask::libraries,
            ),
            counts: Resource::cached(
                cx,
                prepare::key("library.counts", &id),
                FRESH,
                |page: &mut Self| &mut page.counts,
                move |client| ask::library_header_counts(client, for_counts),
            ),
            genres: Resource::cached(
                cx,
                prepare::key("library.genres", &id),
                FRESH,
                |page: &mut Self| &mut page.genres,
                move |client| ask::library_genres(client, for_genres),
            ),
            series: None,
            pick: pick::Pick::new(cx.entity_id()),
            flow: Flow::new(cx.entity_id()),
            state: state.clone(),
            shown_state: state.clone(),
            platforms: Vec::new(),
            account: None,
            _bar: cx.subscribe(&bar, |page: &mut Self, _, changed: &BrowseBarChanged, cx| {
                page.change_state(changed.0.clone(), cx);
            }),
            bar,
            _keys: Self::escape_closes_pick(cx),
            first: Loadable::Loading,
            cards: Vec::new(),
            shelf: Default::default(),
            flock: flock::Flock::new(cx.entity_id()),
            _spectrum: cx.subscribe(&spectrum, |page: &mut Self, _, over: &spectrum::SpectrumOver, cx| {
                page.over(over.0.clone(), cx);
            }),
            spectrum,
            tint: Default::default(),
            next: None,
            total: 0,
            loading_more: false,
            generation: 0,
            pane: Pane::vertical("library-scroll", &page::scroll(cx), Self::content, cx),
            grid_top: Rc::new(Cell::new(prepare::above_grid(window))),
            deletion,
            external: cx.new(crate::search::external::ExternalResults::new),
            // Le compte change (connexion, profil) : la grille se redemande.
            _session: session::observe(cx, |page, cx| page.load_first(cx)),
            id,
        };
        if !query.is_empty() {
            page.adopt_address(query, window, cx);
            return page;
        }
        // Son tri à elle, ou la barre telle qu'on l'avait laissée.
        page.bar.update(cx, |bar, cx| bar.set_state(state, window, cx));
        page.remount(cx);
        page.load_first(cx);
        page
    }

    /// La barre a changé d'état : la grille se redemande, son tri se retient. Un titre tiré au hasard ne
    /// répond plus aux nouveaux filtres : il s'en va.
    fn change_state(&mut self, state: LibraryBrowseState, cx: &mut Context<Self>) {
        self.keep_grid(cx);
        let sorted = (&self.state.sort_by, &self.state.sort_order) != (&state.sort_by, &state.sort_order);
        if sorted {
            sort::keep(&self.id, &state, cx);
        } else if self.pick.card.is_some() {
            self.close_pick(cx);
        }
        self.state = state;
        comeback::keep(KEPT, self.state.clone(), cx);
        // La couleur et le titre sont la même réponse du serveur : la grille se range ici, sans la redemander.
        let same_answer = sort::wire(&self.state) == sort::wire(&self.shown_state);
        if same_answer && matches!(self.first, Loadable::Ready(())) {
            self.shown_state = self.state.clone();
            self.settle(&[], cx);
            cx.notify();
            return;
        }
        self.remount(cx);
        self.load_first(cx);
        self.index_deletable(cx);
        cx.notify();
    }

    fn library(&self) -> Option<&LibraryEntry> {
        self.libraries.get()?.iter().find(|entry| entry.view.id == self.id)
    }

    /// L'image dont la page porte la couleur d'elle-même : le titre proposé, la série en cours.
    fn own_image(&self) -> Option<String> {
        let shown = self.pick.card.as_ref();
        let card = shown.or_else(|| self.series_shown().map(|now| &now.card))?;
        card.banner_url.clone().or_else(|| card.poster_url.clone())
    }

    /// La page reprend la sienne.
    fn wear_own(&mut self, cx: &mut Context<Self>) {
        match self.own_image() {
            Some(image) => film::show(Some(&image), cx),
            None => film::clear(cx),
        }
    }

    /// Le pointeur est sur une affiche (dans la grille, dans le spectre), ou l'a quittée.
    fn over(&mut self, poster: Option<String>, cx: &mut Context<Self>) {
        let own = self.own_image();
        self.tint.over(poster, own, cx);
    }

    /// Une recherche ou des filtres posés (le tri n'en est pas un).
    fn narrowed(&self) -> bool {
        let bare = LibraryBrowseState {
            sort_by: self.state.sort_by.clone(),
            sort_order: self.state.sort_order.clone(),
            ..LibraryBrowseState::default()
        };
        self.state != bare
    }

    /// La série en cours, quand sa scène se montre : une bibliothèque de séries, sans filtre ni choix en cours.
    fn series_shown(&self) -> Option<&series::SeriesNow> {
        if self.narrowed() || self.deletion.active || self.pick.card.is_some() {
            return None;
        }
        self.series.as_ref()?.get()?.as_ref()
    }

    /// Les nombres, sur deux lignes : « 22 titres, 17 non vus », « 2 en cours, 1 favori · 20 h 18 en tout ».
    fn facts(&self) -> Vec<String> {
        let count = |key: &str, count: i64| i18n::tr_with(key, &[("count", count.to_string())]);
        let Some([total, unwatched, resuming, favorites]) = self.counts.get().copied().flatten() else {
            let known = matches!(self.first, Loadable::Ready(())) && !self.narrowed();
            return known.then(|| count("library:titles", self.total)).into_iter().collect();
        };
        let some = |key: &str, number: u32| (number > 0).then(|| count(key, i64::from(number)));
        let first = [
            Some(count("library:titles", i64::from(total))),
            some("library:statUnwatched", unwatched),
        ];
        // « 20 h 18 en tout ».
        let time = self.shelf.ticks.filter(|_| !self.narrowed()).and_then(length);
        let whole = time.map(|time| i18n::tr_with("mue:library.whole", &[("time", time)]));
        let second = [
            some("library:statInProgress", resuming),
            some("library:statFavorites", favorites),
            whole,
        ];
        let line = |parts: &[Option<String>]| parts.iter().flatten().cloned().collect::<Vec<_>>().join(", ");
        [line(&first), line(&second)]
            .into_iter()
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// La durée de tous ses films, une fois la bibliothèque lue en entier (`arrange` la retient).
    fn whole_ticks(&self, cx: &gpui::App) -> Option<i64> {
        if self.next.is_some() || self.narrowed() || self.cards.is_empty() {
            return None;
        }
        (self.cards.iter())
            .map(|card| {
                let item = &card.read(cx).model().item;
                (item.r#type == "Movie").then(|| item.run_time_ticks.unwrap_or(0))
            })
            .sum()
    }
}

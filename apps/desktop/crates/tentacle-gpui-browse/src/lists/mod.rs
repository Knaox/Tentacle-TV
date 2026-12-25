//! MA LISTE (`/watchlist`) et MES FAVORIS (`/favorites`) : le nom de la liste et sa phrase, ses gestes
//! (« Partager », « Lancer la soirée »), la barre, puis ses titres — Ma liste en lignes, chacune son ruban,
//! Mes favoris en grandes affiches. La liste vient du moteur (`userListPage`), relue quand il dit qu'elle a
//! bougé ; c'est lui qui filtre, trie et sort de Ma liste ce qui est vu (D-50), et y range les titres À LA DEMANDE —
//! gardés, pas encore sur le serveur (`absent.rs`, leur filtre `presence.rs`).
mod absent;
mod actions;
pub mod address;
mod controls;
mod groups;
mod matches;
mod panel;
mod prepare;
mod presence;
mod query;
mod rows;
mod selection;
mod sync;
mod tiles;
mod view;
mod wall;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Context, Entity, Subscription, Window, prelude::*};
use tentacle_client::{Event, LibraryEvent, ListPresence, UserList, UserListPage};
use tentacle_gpui_kit::cards::{CardShape, TitleCard};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::rail::Rail;
use tentacle_gpui_kit::{i18n, page, route, session};

use crate::library::bar::{BarOptions, BrowseBar, BrowseBarChanged};
use crate::library::flock::Flock;
use crate::library::sort::LIST_SORTS;
use crate::library::tint::Tint;
use crate::titles::store;
pub(crate) use actions::play_title;
pub(crate) use prepare::prepare;
use query::{ListQuery, list_view_stored, load, store_list_view};

/// La fraîcheur de la liste.
const FRESH: Duration = Duration::from_secs(30);

pub struct ListPage {
    list: UserList,
    query: ListQuery,
    /// La vue LISTE (Ma liste) plutôt que la grille : un réglage de l'appareil.
    list_view: bool,
    /// Les titres retirés d'ici, en attendant que le moteur relise la liste.
    removed: HashSet<String>,
    /// « Sélectionner » : les cases, et ce qui est coché (cibles de liste).
    selecting: bool,
    selected: HashSet<String>,
    /// « Partager ma liste » se propose (la règle du moteur : `ShareAccess`).
    share_allowed: bool,
    /// Mes favoris regroupés : les sections repliées (leur clé).
    collapsed: HashSet<String>,
    found: Resource<UserListPage>,
    cards: Vec<Entity<TitleCard>>,
    /// Un tri, un filtre, un titre retiré : les affiches volent à leur place.
    flock: Flock,
    /// « 94 % pour vous », par titre (Ma liste).
    matches: matches::Matches,
    /// Survolée, la grille ne bouge pas sous le curseur (H-30, `sync.rs`).
    hold: sync::GridHold,
    /// « Reprendre » (Ma liste) : les titres commencés, en vignettes qui lancent la lecture.
    resume: Entity<Rail>,
    resume_models: Vec<tentacle_client::CardModel>,
    /// La barre de la bibliothèque (recherche, tri, filtres) : elle fait avancer `query.state`.
    bar: Entity<BrowseBar>,
    pane: Pane,
    /// Où commencent les titres dans la page (relevé à chaque image).
    body_top: Rc<Cell<f32>>,
    /// La page prend la couleur du titre visé.
    tint: Tint,
    _bar: Subscription,
    _session: Subscription,
    _events: Subscription,
    _route: Subscription,
    /// Les titres à la demande : leur état, leur demande, leurs marques redessinent la page.
    _titles: store::Watch,
}

fn key_of(list: UserList) -> &'static str {
    match list {
        UserList::Watchlist => "watchlist",
        UserList::Favorites => "favorites",
    }
}

impl ListPage {
    /// `arrived` : l'adresse d'arrivée (`?progress=`, `?group=`).
    pub fn new(list: UserList, arrived: &route::Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let options = BarOptions {
            show_status: false,
            show_favorite: list == UserList::Watchlist,
            sorts: &LIST_SORTS,
            sorts_lead: false,
        };
        let bar = cx.new(|cx| BrowseBar::new(options, window, cx));
        panel::install_slots(&bar, list, cx);
        panel::ask_share_access(cx);
        let (arrival, key) = prepare::arrival_of(list, arrived, cx);
        Self {
            list,
            query: arrival.clone(),
            list_view: list == UserList::Watchlist && list_view_stored(cx),
            removed: HashSet::new(),
            selecting: false,
            share_allowed: false,
            selected: HashSet::new(),
            collapsed: HashSet::new(),
            // Seule la demande d'arrivée (sans filtre) passe par le cache.
            found: Resource::cached(
                cx,
                key,
                FRESH,
                |page: &mut Self| &mut page.found,
                move |client| load(client, list, arrival.clone()),
            ),
            cards: Vec::new(),
            flock: Flock::new(cx.entity_id()),
            resume: cx.new(|cx| {
                Rail::new(
                    "watchlist.resume",
                    i18n::tr("watchlist:resumeTitle"),
                    CardShape::Landscape,
                    cx,
                )
                .subtitle(i18n::tr("watchlist:resumeHint"))
            }),
            resume_models: Vec::new(),
            hold: Default::default(),
            matches: Default::default(),
            _bar: cx.subscribe(&bar, |page: &mut Self, _, changed: &BrowseBarChanged, cx| {
                let state = changed.0.clone();
                page.set_query(|query| query.state = state, cx);
            }),
            bar,
            pane: Pane::vertical("list-scroll", &page::scroll(cx), Self::content, cx),
            body_top: Rc::new(Cell::new(300.0)),
            tint: Tint::default(),
            // La session ou les fonctions du serveur changent : on relit (« Partager » compris).
            _session: session::observe(cx, |page, cx| {
                page.reload(cx);
                panel::ask_share_access(cx);
            }),
            _titles: store::observe(cx),
            _route: route::observe(cx, |page: &mut Self, cx| page.route_changed(cx)),
            // Le moteur dit que les listes ont bougé (un titre ajouté ailleurs, un titre vu) : on relit.
            _events: engine::on_event(cx, |page: &mut Self, event, cx| {
                if let Event::Library(LibraryEvent::HomeUpdate { query_keys, .. }) = event
                    && query_keys
                        .iter()
                        .any(|key| key.first().map(String::as_str) == Some(key_of(page.list)))
                {
                    page.reload(cx);
                }
            }),
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let (list, query) = (self.list, self.query.clone());
        self.found
            .reload(cx, |page| &mut page.found, move |client| load(client, list, query));
    }

    /// Un contrôle a changé la demande : on relit, la grille d'avant restant affichée.
    fn set_query(&mut self, change: impl FnOnce(&mut ListQuery), cx: &mut Context<Self>) {
        let before = self.query.clone();
        change(&mut self.query);
        if self.query != before {
            self.follow_address(cx);
            self.reload(cx);
            cx.notify();
            // Les étapes et le type vivent dans la barre : elle se redessine aussi.
            self.bar.update(cx, |_, cx| cx.notify());
        }
    }

    /// « Reprendre » : Ma liste entière (aucune étape, aucun filtre), s'il y a des titres commencés.
    fn shows_resume(&self, cx: &gpui::App) -> bool {
        self.list == UserList::Watchlist
            && self.query.stage == "all"
            && !self.query.is_filtered()
            // En lignes, chaque titre commencé dit déjà ce qu'il en reste, son ruban à moitié vu.
            && !self.list_view
            && !self.selecting
            // La rangée tient ce qu'on a sous la main : son dernier titre vu ne la fait pas disparaître sous un clic.
            && !self.resume.read(cx).is_empty()
    }

    /// Tous, sur le serveur, à la demande : le choix se retient sur l'appareil.
    fn set_presence(&mut self, wanted: ListPresence, cx: &mut Context<Self>) {
        presence::store(self.list, wanted, cx);
        self.set_query(|query| query.presence = wanted, cx);
    }

    fn set_list_view(&mut self, list_view: bool, cx: &mut Context<Self>) {
        if self.list_view != list_view {
            self.list_view = list_view;
            store_list_view(list_view, cx);
            cx.notify();
            self.bar.update(cx, |_, cx| cx.notify());
        }
    }
}

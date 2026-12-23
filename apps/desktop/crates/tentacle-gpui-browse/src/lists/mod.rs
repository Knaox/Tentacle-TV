//! MA LISTE (`/watchlist`) et MES FAVORIS (`/favorites`) — `pages/Watchlist.tsx`,
//! `pages/Favorites.tsx` du web : la bannière de la liste (le fond d'un de ses titres, son nom,
//! son nombre), le panneau d'outils (étapes et type pour Ma liste, grille ou liste), puis ses
//! affiches en grille. La liste vient du moteur (`userListPage`), relue quand il dit qu'elle a
//! bougé ; c'est lui qui filtre, trie et sort de Ma liste ce qui est vu (D-50).
mod actions;
pub mod address;
mod controls;
mod groups;
mod panel;
mod query;
mod rows;
mod selection;
mod sync;
mod tiles;

use std::collections::HashSet;
use std::time::Duration;

use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_client::{Event, LibraryEvent, UserList, UserListPage};
use tentacle_gpui_kit::cards::{CardShape, TitleCard};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::rail::Rail;
use tentacle_gpui_kit::{components, i18n, page, rail, route, session, theme};

use crate::frame::page_frame;
use crate::library::banner::{BannerText, collection_banner, collection_banner_height};
use crate::library::bar::{BarOptions, BrowseBar, BrowseBarChanged};
use crate::library::grid;
use query::{ListQuery, group_key, list_view_stored, load, store_list_view};

/// La fraîcheur de la liste.
const FRESH: Duration = Duration::from_secs(30);
/// La marge de la grille (`md:px-8`).
const GRID_GUTTER: f32 = 32.0;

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
    /// Survolée, la grille ne bouge pas sous le curseur (H-30, `sync.rs`).
    hold: sync::GridHold,
    /// « Reprendre » (Ma liste) : les titres commencés, en vignettes qui lancent la lecture.
    resume: Entity<Rail>,
    resume_models: Vec<tentacle_client::CardModel>,
    /// La barre de la bibliothèque (recherche, tri, filtres) : elle fait avancer `query.state`.
    bar: Entity<BrowseBar>,
    scroll: ScrollHandle,
    _bar: Subscription,
    _session: Subscription,
    _events: Subscription,
    _route: Subscription,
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
        };
        let bar = cx.new(|cx| BrowseBar::new(options, window, cx));
        panel::install_slots(&bar, list, cx);
        panel::ask_share_access(cx);
        // L'étape et le regroupement de l'adresse (Mes favoris, sinon le dernier de l'appareil).
        let (stage, group) = address::wanted(list, arrived, cx);
        let arrival = ListQuery {
            stage,
            group,
            ..ListQuery::default()
        };
        let group = group_key(arrival.group);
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
                QueryKey::new("list.page", &(key_of(list), group, stage)),
                FRESH,
                |page: &mut Self| &mut page.found,
                move |client| load(client, list, arrival.clone()),
            ),
            cards: Vec::new(),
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
            _bar: cx.subscribe(&bar, |page: &mut Self, _, changed: &BrowseBarChanged, cx| {
                let state = changed.0.clone();
                page.set_query(|query| query.state = state, cx);
            }),
            bar,
            scroll: page::scroll(cx),
            // La session ou les fonctions du serveur changent : on relit (« Partager » compris).
            _session: session::observe(cx, |page, cx| {
                page.reload(cx);
                panel::ask_share_access(cx);
            }),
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
    fn shows_resume(&self) -> bool {
        self.list == UserList::Watchlist
            && self.query.stage == "all"
            && !self.query.is_filtered()
            && !self.selecting
            && !self.resume_models.is_empty()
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

impl Render for ListPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_cards(cx);
        let (title, kicker) = match self.list {
            UserList::Watchlist => (i18n::tr("common:myList"), i18n::tr("watchlist:kicker")),
            UserList::Favorites => (i18n::tr("common:myFavorites"), i18n::tr("favorites:kicker")),
        };
        let featured = self
            .cards
            .iter()
            .find_map(|card| card.read(cx).model().banner_url.clone());
        let width = f32::from(rail::page_width(window)) - 2.0 * GRID_GUTTER;
        let columns = grid::columns(width, f32::from(tentacle_gpui_kit::page::width(window)));
        let card_width = grid::card_width(width, columns);
        let stride = grid::row_stride(card_width);
        for card in &self.cards {
            card.update(cx, |card, cx| card.set_width(px(card_width), cx));
        }
        let grid_top = f32::from(collection_banner_height(window)) - 56.0 + 24.0;
        let rows = grid::row_count(self.cards.len(), columns);
        // Les rangées posées : celles que l'écran montre (une liste se monte entière sous les cases).
        let visible = grid::visible_rows(
            rows,
            f32::from(page::scroll_top(cx)) - grid_top,
            f32::from(window.viewport_size().height),
            stride,
        );
        let (body, facts, panel) = match self.found.state() {
            Loadable::Loading => (
                div()
                    .flex()
                    .gap(px(grid::GAP))
                    .children((0..columns).map(|index| {
                        components::skeleton(
                            ("list-skeleton", index),
                            px(card_width),
                            px(card_width * 1.5),
                            theme::RADIUS_LG,
                        )
                    }))
                    .into_any_element(),
                Vec::new(),
                None,
            ),
            Loadable::Failed(refused) => (
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element(),
                Vec::new(),
                None,
            ),
            Loadable::Ready(found) => {
                let facts = panel::summary_facts(self.list, found);
                let found = found.clone();
                self.feed_bar(&found, window, cx);
                // Mes favoris : le bilan en tuiles, sous le panneau.
                let tiles = (found.total > 0 && self.list == UserList::Favorites)
                    .then(|| self.favorites_tiles(&found.tiles, cx));
                let panel = (found.total > 0).then(|| {
                    div()
                        .child(div().mb(px(24.0)).child(self.bar.clone()))
                        .children(tiles)
                        .into_any_element()
                });
                let shown: Vec<Entity<TitleCard>> = self
                    .cards
                    .iter()
                    .filter(|card| !self.removed.contains(&card.read(cx).model().list_target_id))
                    .cloned()
                    .collect();
                let body = if shown.is_empty() {
                    self.empty_body(&found, cx).into_any_element()
                } else if self.list_view && self.list == UserList::Watchlist {
                    let rows: Vec<_> = found
                        .cards
                        .iter()
                        .zip(&found.rows)
                        .filter(|(card, _)| !self.removed.contains(&card.list_target_id))
                        .map(|(card, facts)| self.list_row(card, facts, cx).into_any_element())
                        .collect();
                    div().flex().flex_col().gap(px(8.0)).children(rows).into_any_element()
                } else if !found.groups.is_empty() {
                    self.grouped_body(&found.groups, &shown, columns, stride, cx)
                        .into_any_element()
                } else if self.selecting {
                    self.selectable_grid(&shown, columns, stride, cx).into_any_element()
                } else {
                    grid::poster_grid(&shown, columns, stride, visible).into_any_element()
                };
                (self.held_body(body, cx), facts, panel)
            }
        };
        let text = BannerText { kicker, title, facts };
        let content = div()
            .pb(px(80.0))
            .child(collection_banner(key_of(self.list), featured, text, window))
            .child(
                div()
                    .relative()
                    .mt(px(-56.0))
                    // `-mt-14 pt-6` (`CollectionPage`) : la bibliothèque n'a pas ce `pt-6`, les listes si.
                    .pt(px(24.0))
                    .px(px(GRID_GUTTER))
                    .children(panel)
                    .children(
                        self.shows_resume()
                            .then(|| div().mb(px(8.0)).child(self.resume.clone())),
                    )
                    .child(body),
            );
        let selection_bar = self.selecting.then(|| self.selection_bar(cx));
        page_frame("list-scroll", &self.scroll, content.into_any_element()).children(selection_bar)
    }
}

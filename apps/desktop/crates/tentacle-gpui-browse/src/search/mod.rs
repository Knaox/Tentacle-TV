//! LA RECHERCHE (`/search`, `/search?q=…`) — `pages/Search.tsx` du web : le champ, puis ce que la
//! bibliothèque a trouvé, par groupes (films, séries, collections, épisodes, personnes). La
//! saisie posée 250 ms devient une demande au moteur ; Entrée la lance tout de suite et la garde
//! dans les recherches récentes. Le clic d'une carte ouvre sa fiche (la carte du kit), celui
//! d'une personne sa page.
mod address;
pub mod browse;
mod deletion_host;
mod empty;
pub(crate) mod external;
mod follow;
mod groups;
mod header;
mod load;
mod nothing;
pub mod palette;
mod people;
mod results;
mod top;

use std::time::Duration;

use gpui::{AnyElement, App, Context, Entity, IntoElement, Render, Subscription, Task, Window, div, prelude::*, px};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::components::{self, InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{bench, i18n, page, rail, route, session};

use crate::library::grid;
pub(crate) use address::encode;
use groups::Groups;
use header::SearchTab;
use load::SearchFound;

// `DEBOUNCE_MS` de la référence ; la marge de la page (`md:px-12`) ; les vignettes d'épisodes par
// ligne ; la plus petite affiche d'une grille de résultats (`PosterGrid`).
const DEBOUNCE: Duration = Duration::from_millis(250);
const GUTTER: f32 = 48.0;
const EPISODE_COLUMNS: usize = 4;
const POSTER_MIN: f32 = 140.0;

pub struct SearchPage {
    input: Entity<InputState>,
    /// La saisie cherchée (posée) ; vide : rien n'est demandé.
    query: String,
    found: Resource<SearchFound>,
    /// Ce que les cartes montrent déjà (elles ne se refont qu'à une réponse neuve).
    shown: Option<SearchFound>,
    groups: Groups,
    /// Ce que les extensions trouvent hors bibliothèque (sous les résultats, jamais devant).
    external: Entity<external::ExternalResults>,
    /// Les saisons qui manquent aux séries trouvées et se demandent encore (par clé « tv:… »).
    gaps: std::collections::BTreeMap<String, usize>,
    /// La page sans saisie : les recherches récentes, les genres à parcourir.
    recents: Resource<Vec<String>>,
    discover: Resource<Vec<(String, i64)>>,
    /// L'onglet (`?tab=`) : « Tout », ou un seul type.
    tab: SearchTab,
    pane: Pane,
    debounce: Option<Task<()>>,
    /// Le parcours d'une personne, d'un genre, d'un studio (l'adresse le demande).
    browse: Option<(tentacle_client::BrowseTarget, Entity<browse::BrowsePage>)>,
    pending: Option<String>, // Une saisie venue de l'adresse, posée dans le champ au prochain rendu.
    deletion: crate::deletion::Deletion, // Supprimer des titres (`deletion_host`).
    _subscriptions: [Subscription; 3],
}

impl SearchPage {
    pub fn new(query: Option<String>, tab: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = query.unwrap_or_default().trim().to_owned();
        let typed = query.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(i18n::tr("search:placeholder"))
                .default_value(typed)
        });
        // Le champ a le focus dès l'arrivée : ⌘K puis la frappe, sans clic.
        input.update(cx, |state, cx| state.focus(window, cx));
        let subscriptions = [
            cx.subscribe(&input, |page, _, event: &InputEvent, cx| match event {
                InputEvent::Change => page.typed(cx),
                InputEvent::PressEnter { .. } => page.submit(cx),
                _ => {}
            }),
            // Le compte change (profil) : ses droits aussi, on redemande.
            session::observe(cx, |page: &mut Self, cx| page.run(cx)),
            // L'adresse change sans refaire la page (`keep_in_place`) : la page la reprend.
            route::observe(cx, |page: &mut Self, cx| page.route_changed(cx)),
        ];
        let browse = follow::browse_of(&route::current(cx))
            .map(|(target, name)| (target.clone(), cx.new(|cx| browse::BrowsePage::new(target, name, cx))));
        let mut page = Self {
            input,
            query: String::new(),
            found: Resource::idle(),
            shown: None,
            groups: Groups::default(),
            external: cx.new(external::ExternalResults::new),
            gaps: Default::default(),
            recents: Resource::remembered(
                cx,
                QueryKey::new("search.recents", &()),
                |page: &mut Self| &mut page.recents,
                empty::recents,
            ),
            discover: Resource::remembered(
                cx,
                QueryKey::new("search.genres", &()),
                |page: &mut Self| &mut page.discover,
                empty::genres,
            ),
            tab: tab.map(SearchTab::from_key).unwrap_or_default(),
            pane: Pane::vertical("search-scroll", &page::scroll(cx), Self::content, cx),
            debounce: None,
            browse,
            pending: None,
            deletion: crate::deletion::Deletion::new(None, cx),
            _subscriptions: subscriptions,
        };
        page.query = query;
        page.run(cx);
        page
    }

    fn value(&self, cx: &App) -> String {
        self.input.read(cx).value().trim().to_owned()
    }

    /// La frappe : posée `DEBOUNCE`, elle devient la saisie cherchée.
    fn typed(&mut self, cx: &mut Context<Self>) {
        self.debounce = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let _ = page.update(cx, |page, cx| page.settle(cx));
        }));
    }

    fn settle(&mut self, cx: &mut Context<Self>) {
        let value = self.value(cx);
        if value != self.query {
            self.query = value;
            self.run(cx);
        }
    }

    /// Entrée : la saisie part tout de suite, et entre dans les recherches récentes.
    fn submit(&mut self, cx: &mut Context<Self>) {
        self.debounce = None;
        self.settle(cx);
        if !self.query.is_empty() {
            let (client, query) = (engine::client(cx), self.query.clone());
            cx.spawn(async move |_, _| load::remember(client, query).await).detach();
        }
    }

    /// Un onglet : un seul type en demande plus (ou « Tout », moins) — la recherche repart.
    pub(super) fn set_tab(&mut self, tab: SearchTab, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.tab, tab) != tab {
            self.run(cx);
        }
    }

    /// Une recherche relancée (récente, genre) : la saisie devient celle-ci, tout de suite.
    pub(super) fn search_for(&mut self, query: String, window: &mut Window, cx: &mut Context<Self>) {
        self.input
            .update(cx, |input, cx| input.set_value(query.clone(), window, cx));
        self.debounce = None;
        self.query = query;
        self.run(cx);
    }

    /// La croix du champ : la saisie s'efface, la page revient à son état vide.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.debounce = None;
        self.query.clear();
        self.run(cx);
    }

    fn run(&mut self, cx: &mut Context<Self>) {
        self.leave_deletion(cx);
        self.write_address(cx);
        // Hors bibliothèque : seulement là où l'on cherche des œuvres (tout, films, séries).
        let beyond = if external::wanted(self.tab.key()) {
            self.query.clone()
        } else {
            String::new()
        };
        self.external
            .update(cx, |external, cx| external.search(&beyond, Vec::new(), cx));
        if self.query.is_empty() {
            self.found = Resource::idle();
        } else {
            let (query, wide) = (self.query.clone(), self.tab != SearchTab::All);
            // Cherché tout à l'heure (un retour, un mot effacé) : ses résultats d'abord, relus derrière.
            self.found = Resource::remembered(
                cx,
                QueryKey::new("search.found", &(&query, wide)),
                |page: &mut Self| &mut page.found,
                move |client| load::search_found(client, query, wide),
            );
        }
        cx.notify();
    }
}

impl Render for SearchPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((_, view)) = &self.browse {
            return div().size_full().child(view.clone()).into_any_element();
        }
        let bar = self.deletion.active.then(|| crate::deletion::selection_bar(self, cx));
        div()
            .relative()
            .size_full()
            .child(self.pane.element())
            .children(bar)
            .into_any_element()
    }
}

impl SearchPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.apply_pending(window, cx);
        self.sync_cards(cx);
        let p = theme::palette();
        let width = f32::from(rail::page_width(window)) - 2.0 * GUTTER;
        // `PosterGrid` : `repeat(auto-fill, minmax(140px, 1fr))` — plus petit que la bibliothèque (REC-9).
        let columns = (((width + grid::GAP) / (POSTER_MIN + grid::GAP)).floor() as usize).max(1);
        let poster = grid::card_width(width, columns);
        let episode = grid::card_width(width, EPISODE_COLUMNS);
        let query = self.query.clone();
        let body: AnyElement = match self.found.state() {
            _ if query.is_empty() => self.empty_page(width, cx),
            Loadable::Loading => div()
                .mt(px(32.0))
                .children(bench::probe("search-loading"))
                .child(div().text_color(p.text_secondary).child(i18n::tr("search:searching")))
                .child(
                    div()
                        .mt(px(16.0))
                        .flex()
                        .gap(px(grid::GAP))
                        .children((0..columns).map(|index| {
                            components::skeleton(
                                ("search-skeleton", index),
                                px(poster),
                                px(poster * 1.5),
                                theme::RADIUS_LG,
                            )
                        })),
                )
                .into_any_element(),
            Loadable::Failed(refused) => {
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
            }
            Loadable::Ready(found) if found.is_empty() => {
                let found = found.clone();
                self.no_results(&found, poster, cx)
            }
            Loadable::Ready(found) => {
                let found = found.clone();
                self.results(&found, poster, episode, cx)
            }
        };
        let filled = !self.value(cx).is_empty();
        let on_clear = cx.listener(|page, _: &gpui::ClickEvent, window, cx| page.clear(window, cx));
        let found = self.found.get();
        let totals = found.map(|found| found.totals).unwrap_or_default();
        let episodes = found.map(|found| found.episodes.len() as i64);
        let page = cx.entity().downgrade();
        let tabs = (!query.is_empty()).then(|| {
            header::tabs(
                self.tab,
                |tab| match tab {
                    SearchTab::All => None,
                    SearchTab::Movies => totals[0],
                    SearchTab::Series => totals[1],
                    SearchTab::Collections => totals[2],
                    SearchTab::People => totals[3],
                    SearchTab::Episodes => episodes,
                },
                move |tab, cx| {
                    let _ = page.update(cx, |page, cx| page.set_tab(tab, cx));
                },
            )
        });
        div()
            .pt(theme::TOPNAV_HEIGHT + px(24.0))
            .px(px(GUTTER))
            .pb(px(96.0))
            .child(header::field(&self.input, filled, on_clear))
            .children(tabs)
            .child(body)
            .into_any_element()
    }
}

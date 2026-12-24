//! LA RECHERCHE (`/search`, `/search?q=…`) : la saisie est le titre de la page, à la taille d'une affiche ;
//! dessous, le premier résultat en grand, la personne et les titres suivants à côté, puis le reste par
//! groupes (films, séries, collections, épisodes, personnes). La page prend les couleurs du premier
//! résultat. Une saisie nouvelle garde à l'écran ce qui y est jusqu'à sa réponse : jamais de page vide
//! entre deux lettres. Entrée la garde dans les recherches récentes.
mod address;
pub mod browse;
mod deletion_host;
mod empty;
pub(crate) mod external;
mod field;
mod follow;
mod groups;
mod header;
mod hero;
mod load;
mod nothing;
pub mod palette;
mod people;
mod results;
mod top;
mod view;

use std::time::Duration;

use gpui::{AnyElement, App, Context, Entity, IntoElement, Render, Subscription, Task, Window, div, prelude::*, px};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::view_slot::{self, ExtensionSlot};
use tentacle_gpui_kit::{i18n, page, route, session};

pub(crate) use address::encode;
use groups::Groups;
use header::SearchTab;
use load::SearchFound;

/// Une saisie posée ce temps devient une demande : une frappe rapide n'en fait pas une par lettre.
const DEBOUNCE: Duration = Duration::from_millis(90);
/// Les vignettes d'épisodes par ligne ; la plus petite affiche d'une grille de résultats.
const EPISODE_COLUMNS: usize = 4;
const POSTER_MIN: f32 = 150.0;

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
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr("mueDiscover:searchField")));
        // Le champ a le focus dès l'arrivée : ⌘K puis la frappe, sans clic.
        input.update(cx, |state, cx| {
            // Le curseur au bout de la saisie venue de l'adresse.
            if !typed.is_empty() {
                state.set_value(typed, window, cx);
            }
            state.focus(window, cx)
        });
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
        self.dress(cx);
        let width = top::room(window);
        let heading = (!self.query.is_empty()).then(|| self.heading(cx));
        let body = self.body(width, cx);
        let on_clear = cx.listener(|page, _: &gpui::ClickEvent, window, cx| page.clear(window, cx));
        div()
            .pt(page::TOP)
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .pb(px(96.0))
            .child(field::field(&self.input, width, window, cx, on_clear))
            .children(heading)
            .child(body)
            .children(self.extensions(window, cx))
            .into_any_element()
    }

    /// Ce que les extensions posent sous les résultats de cette recherche ; rien si aucune n'a rien à dire.
    fn extensions(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if self.query.is_empty() || self.tab != SearchTab::All {
            return None;
        }
        let slot = ExtensionSlot::search(&self.query);
        view_slot::render(view_slot::EXTENSION, &slot, window, cx).map(|view| div().mt(px(56.0)).child(view))
    }
}

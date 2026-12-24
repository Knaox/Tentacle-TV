//! LA PALETTE de recherche (clic du champ de la barre, ⌘K) — `omnibox/Omnibox.tsx` : une feuille
//! posée 10 points sous le bandeau, 760 de large, sur un voile ; un champ (et la complétion en
//! ligne du meilleur résultat), puis ce que le moteur propose (`searchPalette` : meilleur
//! résultat, titres, personnes, épisodes, genres et studios, « tous les résultats » ; saisie vide :
//! recherches récentes, reprises, genres), enfin le pied des raccourcis.
//!
//! Le clavier, comme la référence : ↑ / ↓ parcourent les options (d'un bout à l'autre), ↵ ouvre
//! l'option (ou tous les résultats), ⌘↵ tous les résultats, ⇥ / → acceptent la complétion,
//! Échap ferme. La feuille paraît sans animation (`initial={false}`).
mod frame;
mod reveal;
mod row;
pub(super) mod rows;
mod text;

use std::time::Duration;

use gpui::{App, Context, Entity, FocusHandle, Global, Subscription, Task, Window, prelude::*};
use tentacle_client::{
    Client, LibraryAnswer, LibraryIntent, OmniboxPalette, OmniboxTarget, Refused, SearchQueryAnswer, SearchQueryIntent,
};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::{i18n, layers, route};

/// La frappe se pose ce temps avant de partir (`useOmniboxData`).
const DEBOUNCE: Duration = Duration::from_millis(150);

/// La palette ouverte (une seule), et le focus d'avant, rendu à sa fermeture.
#[derive(Default)]
struct Open(Option<(Entity<Palette>, Option<FocusHandle>)>);
impl Global for Open {}

pub struct Palette {
    input: Entity<InputState>,
    focus: FocusHandle,
    /// La réponse montrée (elle reste pendant qu'une saisie nouvelle se cherche).
    shown: Option<OmniboxPalette>,
    /// L'option active (`-1` : aucune).
    active: i64,
    /// La liste qui défile jusqu'à l'option active (`reveal.rs`).
    reveal: reveal::Reveal,
    fetching: bool,
    debounce: Option<Task<()>>,
    generation: u64,
    _input: Subscription,
}

async fn ask_palette(client: Client, query: String) -> Result<OmniboxPalette, Refused> {
    let locale = Some(i18n::current_lang().code().to_owned());
    // Le nom d'une section hors bibliothèque quand l'extension n'en donne pas.
    let external_label = Some(i18n::tr("search:externalFallback"));
    let intent = LibraryIntent::SearchQuery(SearchQueryIntent::SearchPalette {
        query,
        locale,
        external_label,
    });
    match client.ask(intent).await? {
        LibraryAnswer::SearchQuery(SearchQueryAnswer::SearchPalette(view)) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

fn palette_key(query: &str) -> QueryKey {
    QueryKey::new("search.palette", &(query, i18n::current_lang().code()))
}

/// Le champ qu'on vise : ce que la palette montre à vide (recherches récentes, reprises, genres).
pub fn prepare(cx: &mut App) {
    const FRESH: Duration = Duration::from_secs(60);
    engine::prefetch(cx, palette_key(""), FRESH, |client| ask_palette(client, String::new()));
}

/// Branche le calque de la palette (`init` de la crate).
pub fn install(cx: &mut App) {
    cx.set_global(Open::default());
    layers::register(cx, layers::MODAL, frame::render);
}

/// Ouvre la palette (le champ de la barre, ⌘K) ; déjà ouverte : rien.
pub fn open(window: &mut Window, cx: &mut App) {
    open_with("", window, cx);
}

/// Ouvre la palette avec une saisie déjà posée (`openOmnibox(q)` : « Chercher dans tout Tentacle »).
pub fn open_with(query: &str, window: &mut Window, cx: &mut App) {
    if cx.global::<Open>().0.is_some() {
        return;
    }
    let previous = window.focused(cx);
    let palette = cx.new(|cx| Palette::new(query, window, cx));
    cx.global_mut::<Open>().0 = Some((palette, previous));
    window.refresh();
}

/// Ferme la palette ; le focus revient où il était.
pub fn close(window: &mut Window, cx: &mut App) {
    if let Some((_, Some(previous))) = cx.global_mut::<Open>().0.take() {
        window.focus(&previous, cx);
    }
    window.refresh();
}

/// La palette ouverte, pour le calque.
fn current(cx: &App) -> Option<Entity<Palette>> {
    cx.try_global::<Open>()?.0.as_ref().map(|(palette, _)| palette.clone())
}

/// L'adresse de tous les résultats d'une saisie.
pub fn results_address(query: &str) -> String {
    let query = query.trim();
    if query.is_empty() {
        "/search".to_owned()
    } else {
        format!("/search?q={}", super::encode(query))
    }
}

impl Palette {
    fn new(query: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr("search:placeholder")));
        input.update(cx, |state, cx| {
            if !query.is_empty() {
                state.set_value(query.to_owned(), window, cx);
            }
            state.focus(window, cx);
        });
        let subscription = cx.subscribe(&input, |palette, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                palette.typed(cx);
            }
        });
        let mut palette = Self {
            input,
            focus: cx.focus_handle(),
            shown: None,
            active: -1,
            reveal: reveal::Reveal::new(),
            fetching: false,
            debounce: None,
            generation: 0,
            _input: subscription,
        };
        palette.fetch(cx);
        palette
    }

    /// Les termes pliés de la saisie montrée (le surlignage des lignes).
    fn terms(&self) -> &[String] {
        self.shown.as_ref().map_or(&[], |shown| shown.terms.as_slice())
    }

    fn value(&self, cx: &App) -> String {
        self.input.read(cx).value().to_string()
    }

    /// La réponse montrée répond-elle à la saisie actuelle ?
    fn current(&self, cx: &App) -> bool {
        self.shown.as_ref().is_some_and(|shown| shown.query == self.value(cx))
    }

    fn typed(&mut self, cx: &mut Context<Self>) {
        self.debounce = Some(cx.spawn(async move |palette, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let _ = palette.update(cx, |palette, cx| palette.fetch(cx));
        }));
        cx.notify();
    }

    /// Demande la palette de la saisie ; une réponse en retard sur une autre est ignorée.
    fn fetch(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let (generation, query, client) = (self.generation, self.value(cx), engine::client(cx));
        // Cherchée tout à l'heure (la palette rouverte, une lettre effacée) : sa réponse d'abord.
        let key = palette_key(&query);
        if let Some(known) = engine::recall::<OmniboxPalette>(&key) {
            self.answered(known, cx);
        }
        self.fetching = true;
        cx.spawn(async move |palette, cx| {
            let answer = ask_palette(client, query).await;
            let _ = palette.update(cx, |palette, cx| {
                if palette.generation != generation {
                    return;
                }
                palette.fetching = false;
                if let Ok(view) = answer {
                    engine::keep(&key, view.clone());
                    // Déjà montrée telle quelle : l'option que le clavier vient de choisir reste.
                    if palette.shown.as_ref() != Some(&view) {
                        palette.answered(view, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn answered(&mut self, view: OmniboxPalette, cx: &mut Context<Self>) {
        // Une saisie : la première option est active ; la barre vide : aucune.
        let none = view.query.trim().is_empty() || view.options.is_empty();
        self.active = if none { -1 } else { 0 };
        self.shown = Some(view);
        cx.notify();
    }

    fn set_query(&mut self, query: String, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_value(query, window, cx);
            input.focus(window, cx);
        });
        self.debounce = None;
        self.fetch(cx);
    }

    /// Garde la saisie dans les recherches récentes (`pushRecentSearch`).
    fn remember(&self, cx: &mut Context<Self>) {
        let query = self.value(cx).trim().to_owned();
        if query.is_empty() {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |_, _| {
            let intent = LibraryIntent::SearchQuery(SearchQueryIntent::RecentSearchPush { query });
            let _ = client.ask(intent).await;
        })
        .detach();
    }

    fn go(&self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        self.remember(cx);
        close(window, cx);
        route::navigate(path.as_str(), cx);
    }

    fn all_results(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = self.value(cx);
        if !query.trim().is_empty() {
            self.go(results_address(&query), window, cx);
        }
    }

    /// Une option choisie : une récente remplit le champ, les autres ouvrent leur adresse.
    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let (Some(option), Some(line)) = (shown.options.get(index), shown.lines.get(index)) else {
            return;
        };
        if let OmniboxTarget::Recent { query } = &option.target {
            let query = query.clone();
            self.set_query(query, window, cx);
            return;
        }
        // Une série à compléter : la palette se ferme, puis la feuille de ses saisons s'ouvre.
        if let OmniboxTarget::Seasons { item, key, .. } = &option.target {
            let target = crate::titles::seasons::SeasonTarget {
                series_id: item.get("Id").and_then(|id| id.as_str()).map(str::to_owned),
                key: key.clone(),
                name: line.title.clone(),
                on_requested: None,
            };
            close(window, cx);
            crate::titles::seasons::open(target, cx);
            return;
        }
        if let Some(path) = line.path.clone() {
            self.go(path, window, cx);
        }
    }

    fn play(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.go(format!("/watch/{id}"), window, cx);
    }

    /// Une recherche récente retirée, ou toutes : la palette se relit.
    fn forget(&mut self, query: Option<String>, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |palette, cx| {
            let intent = match query {
                Some(query) => SearchQueryIntent::RecentSearchRemove { query },
                None => SearchQueryIntent::RecentSearchClear {},
            };
            let _ = client.ask(LibraryIntent::SearchQuery(intent)).await;
            let _ = palette.update(cx, |palette, cx| palette.fetch(cx));
        })
        .detach();
    }

    /// La suite proposée (déjà tapée exclue), quand la réponse est celle de la saisie.
    fn completion(&self, cx: &App) -> Option<String> {
        self.current(cx)
            .then(|| self.shown.as_ref()?.completion.clone())
            .flatten()
    }
}

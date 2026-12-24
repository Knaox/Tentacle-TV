//! LA PALETTE de recherche (« Rechercher » dans la colonne, ⌘K) : une feuille de 760 au-dessus de la page
//! qui s'efface dans ses couleurs ; un grand champ (et la suite du meilleur résultat, grisée), puis le
//! premier résultat EN GRAND avec son bouton, aux couleurs de son film, et le reste en lignes. Saisie vide :
//! les reprises, les recherches récentes, les genres.
//!
//! Chaque frappe répond à l'image suivante : d'abord avec ce que la palette a déjà vu (`memory`), puis avec
//! la réponse du serveur, demandée tout de suite — une demande à la fois, jamais une file.
//!
//! Le clavier, comme la référence : ↑ / ↓ parcourent les options (d'un bout à l'autre), ↵ ouvre
//! l'option (ou tous les résultats), ⌘↵ tous les résultats, ⇥ / → acceptent la complétion,
//! Échap ferme.
mod answer;
mod chips;
mod emerge;
mod frame;
mod memory;
mod order;
mod reveal;
mod row;
pub(super) mod rows;
mod text;
mod veil;

use std::time::Duration;

use gpui::{App, Bounds, Context, Entity, FocusHandle, Global, Pixels, Subscription, Task, Window, prelude::*};
use tentacle_client::{
    Client, LibraryAnswer, LibraryIntent, OmniboxPalette, OmniboxTarget, Refused, SearchQueryAnswer, SearchQueryIntent,
};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::theme::Skin;
use tentacle_gpui_kit::{i18n, layers, route};

/// La palette ouverte (une seule), et le focus d'avant, rendu à sa fermeture ; celle qui rentre dans son bouton.
#[derive(Default)]
struct Open(
    Option<(Entity<Palette>, emerge::Emerge, Option<FocusHandle>)>,
    Option<Entity<Palette>>,
);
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
    /// La saisie demandée, sa réponse pas encore là.
    asked: Option<String>,
    /// La saisie a changé pendant l'attente : elle part à la réponse, ou à bout de patience.
    waiting: Option<Task<()>>,
    /// La peau du premier résultat, et la lecture de son image.
    skin: Option<Skin>,
    skin_of: Option<String>,
    reading: Option<Task<()>>,
    /// D'où elle sort, où elle rentre (`emerge.rs`).
    emerge: emerge::Emerge,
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

/// Le champ qu'on vise : ce que la palette montre à vide (reprises, recherches récentes, genres), su d'avance.
pub fn prepare(cx: &mut App) {
    const FRESH: Duration = Duration::from_secs(60);
    let key = QueryKey::new("search.palette", &i18n::current_lang().code());
    let ask = |client| ask_palette(client, String::new());
    engine::prefetch_then(cx, key, FRESH, ask, |view: &OmniboxPalette, _| {
        let memory = memory::memory();
        // Une réponse plus récente (la palette a été ouverte depuis) reste.
        if memory.borrow().answer("").is_none() {
            memory.borrow_mut().learn(&order::arranged(view.clone()));
        }
    });
}

/// Branche le calque de la palette (`init` de la crate).
pub fn install(cx: &mut App) {
    cx.set_global(Open::default());
    layers::register(cx, layers::MODAL, frame::render);
}

/// Ouvre la palette (le champ de la barre, ⌘K) ; déjà ouverte : rien. `anchor` : le bouton d'où elle sort.
pub fn open(anchor: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut App) {
    show("", anchor, window, cx);
}

/// Ouvre la palette avec une saisie déjà posée (`openOmnibox(q)` : « Chercher dans tout Tentacle »).
pub fn open_with(query: &str, window: &mut Window, cx: &mut App) {
    show(query, None, window, cx);
}

fn show(query: &str, anchor: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut App) {
    if cx.global::<Open>().0.is_some() {
        return;
    }
    let previous = window.focused(cx);
    let palette = cx.new(|cx| Palette::new(query, anchor, window, cx));
    let emerge = palette.read(cx).emerge.clone();
    let open = cx.global_mut::<Open>();
    (open.0, open.1) = (Some((palette, emerge, previous)), None);
    window.refresh();
}

/// Ferme la palette ; le focus revient où il était, tout de suite. Elle, elle rentre dans son bouton : on ne la touche
/// plus.
pub fn close(window: &mut Window, cx: &mut App) {
    if let Some((palette, emerge, previous)) = cx.global_mut::<Open>().0.take() {
        if let Some(previous) = previous {
            window.focus(&previous, cx);
        }
        emerge.withdraw(window, cx);
        cx.global_mut::<Open>().1 = Some(palette);
    }
    window.refresh();
}

/// La palette ouverte, pour le calque.
fn current(cx: &App) -> Option<Entity<Palette>> {
    let open = cx.try_global::<Open>()?;
    let palette = open.0.as_ref().map(|(palette, ..)| palette);
    palette.or(open.1.as_ref()).cloned()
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
    fn new(query: &str, anchor: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr("search:launcher")));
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
            asked: None,
            waiting: None,
            skin: None,
            skin_of: None,
            reading: None,
            emerge: emerge::Emerge::from(anchor, cx.entity_id()),
            _input: subscription,
        };
        palette.answer_from_here(cx);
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

    fn set_query(&mut self, query: String, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_value(query, window, cx);
            input.focus(window, cx);
        });
        self.typed(cx);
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

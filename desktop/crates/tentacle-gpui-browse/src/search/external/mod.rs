//! LES RÉSULTATS HORS BIBLIOTHÈQUE d'une recherche — `ExternalSections.tsx`,
//! `ExternalResultsSection.tsx` et `useExternalSearch` : une section par extension qui a trouvé
//! quelque chose, SOUS ce que la bibliothèque montre et jamais devant. Son titre est celui que
//! l'extension a choisi, suivi de son nom ; « Tout voir » ouvre sa propre recherche.
//!
//! Une extension peut répondre vite puis s'étoffer : le moteur dit quand repasser (`retry_ms`),
//! la section garde la place de ses cartes d'ici là. La réponse d'avant reste affichée pendant
//! la frappe. Sans extension qui sait chercher : rien, pas même une attente.
pub mod person;
mod preview;
mod section;

use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Task, Window, div, prelude::*, px};
use tentacle_client::{
    ExternalKind, ExternalSearchAsk, ExternalSearchItem, ExternalSearchPass, LibraryTwin, TitleState, title_key,
    title_media_type,
};
use tentacle_gpui_kit::cards::tray::Click;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bench, engine, i18n};

use crate::titles::{ask, request};
use section::{grid_of, waiting_cell};

/// Titres hors bibliothèque demandés par la page — et dont elle garde la place (`EXTERNAL_SEARCH_LIMIT`).
pub const SEARCH_LIMIT: u32 = 18;
/// Ceux que la page « Tout » montre ; le reste est derrière « Tout voir ».
pub const ALL_TAB_LIMIT: usize = 12;

/// La clé TMDB d'un résultat, quand l'extension l'a donnée : sans elle, la carte n'a ni état ni geste.
pub(super) fn key_of(item: &ExternalSearchItem) -> Option<String> {
    item.tmdb_id
        .map(|id| title_key(title_media_type(item.kind.as_str()), id))
}

pub struct ExternalResults {
    /// La saisie cherchée ; la passe en vol ne vaut que pour elle.
    query: String,
    pass: ExternalSearchPass,
    /// Une extension sait chercher (su dès l'ouverture de la page) : sans elle, pas même une attente.
    available: bool,
    /// La première réponse de cette saisie n'est pas arrivée.
    pending: bool,
    /// Où en est chaque titre, selon l'extension (« movie:603 »).
    states: BTreeMap<String, TitleState>,
    /// Ce que la page montre de cette entité (posé par la page avant chaque rendu).
    kind: Option<ExternalKind>,
    limit: Option<usize>,
    width: f32,
    task: Option<Task<()>>,
}

impl ExternalResults {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Une passe sans saisie ne demande rien aux extensions : elle dit seulement s'il en existe une.
        let client = engine::client(cx);
        cx.spawn(async move |results, cx| {
            let probe = ask::search_pass(&client, ExternalSearchAsk::default()).await;
            let _ = results.update(cx, |results, _| results.available = probe.available);
        })
        .detach();
        Self::idle()
    }

    fn idle() -> Self {
        Self {
            query: String::new(),
            pass: ExternalSearchPass::default(),
            available: false,
            pending: false,
            states: BTreeMap::new(),
            kind: None,
            limit: None,
            width: 0.0,
            task: None,
        }
    }

    /// Il y a quelque chose à montrer ou à attendre : la page dit alors « rien dans la bibliothèque »
    /// au lieu de « aucun résultat ».
    pub fn beyond(&self) -> bool {
        !self.pass.results.is_empty() || self.pending
    }

    /// Ce que la page montre : le type de l'onglet, le nombre de cartes, leur largeur.
    pub fn show(&mut self, kind: Option<ExternalKind>, limit: Option<usize>, width: f32) {
        (self.kind, self.limit, self.width) = (kind, limit, width);
    }

    /// La page cherche `query` (vide : plus rien) ; `library` : ce qu'elle montre déjà.
    pub fn search(&mut self, query: &str, library: Vec<LibraryTwin>, cx: &mut Context<Self>) {
        let query = query.trim().to_owned();
        // Deux lettres : en dessous, une recherche hors bibliothèque n'a pas de sens (`MIN_QUERY`).
        if query.chars().count() < 2 {
            let available = self.available;
            *self = Self {
                available,
                ..Self::idle()
            };
            cx.notify();
            return;
        }
        let fresh = query != self.query;
        self.query = query.clone();
        // Une relance de la même saisie (la bibliothèque vient de répondre) garde l'attente en cours.
        if fresh {
            self.pending = self.available;
        }
        let client = engine::client(cx);
        let lang = i18n::current_lang().code();
        let fallback_label = i18n::tr("search:externalFallback");
        self.task = Some(cx.spawn(async move |results, cx| {
            let mut updates = 0;
            loop {
                let search = ExternalSearchAsk {
                    query: query.clone(),
                    lang: lang.to_owned(),
                    limit: SEARCH_LIMIT,
                    kind: None,
                    fallback_label: fallback_label.clone(),
                    updates,
                    library: library.clone(),
                };
                let pass = ask::search_pass(&client, search).await;
                let retry = pass.retry_ms;
                let keys: Vec<String> = pass
                    .results
                    .iter()
                    .flat_map(|result| result.items.iter().filter_map(key_of))
                    .collect();
                let landed = results.update(cx, |results, cx| {
                    results.available = pass.available;
                    results.pass = pass;
                    results.pending = false;
                    cx.notify();
                });
                if landed.is_err() {
                    return;
                }
                // Les états des titres montrés : la pastille au repos, l'offre au survol.
                let states = ask::states(&client, keys, lang).await;
                let _ = results.update(cx, |results, cx| {
                    results.states.extend(states);
                    cx.notify();
                });
                let Some(wait) = retry else { return };
                cx.background_executor()
                    .timer(Duration::from_millis(u64::from(wait)))
                    .await;
                updates += 1;
            }
        }));
        cx.notify();
    }

    /// La filmographie hors bibliothèque d'une personne (`useExternalFilmography`) : une seule passe,
    /// définitive ; `library` : ce que sa page montre déjà.
    pub fn filmography(
        &mut self,
        person: tentacle_client::SearchPerson,
        library: Vec<LibraryTwin>,
        limit: u32,
        cx: &mut Context<Self>,
    ) {
        self.query = person.name.clone();
        let client = engine::client(cx);
        let lang = i18n::current_lang().code();
        let ask_for = tentacle_client::ExternalFilmographyAsk {
            person,
            lang: lang.to_owned(),
            limit,
            fallback_label: i18n::tr("search:externalFallback"),
            library,
        };
        self.task = Some(cx.spawn(async move |results, cx| {
            let pass = ask::filmography(&client, ask_for).await;
            let keys: Vec<String> = pass
                .results
                .iter()
                .flat_map(|result| result.items.iter().filter_map(key_of))
                .collect();
            let landed = results.update(cx, |results, cx| {
                (results.available, results.pass, results.pending) = (pass.available, pass, false);
                cx.notify();
            });
            if landed.is_ok() {
                let states = ask::states(&client, keys, lang).await;
                let _ = results.update(cx, |results, cx| {
                    results.states.extend(states);
                    cx.notify();
                });
            }
        }));
    }

    /// Le geste « Demander » d'une carte : l'état rendu par l'extension remplace celui de la carte.
    pub(super) fn request_click(&self, key: &str, cx: &mut Context<Self>) -> Option<Click> {
        let offer = self.states.get(key)?.request.clone()?;
        let (key, entity) = (key.to_owned(), cx.entity().downgrade());
        Some(Box::new(move |_, _, cx| {
            let (key, entity) = (key.clone(), entity.clone());
            let settled: request::Settled = Box::new({
                let key = key.clone();
                move |state, cx| {
                    let _ = entity.update(cx, |results, cx| {
                        if let Some(state) = state {
                            results.states.insert(key, state);
                        }
                        cx.notify();
                    });
                }
            });
            request::request(key, &offer, settled, cx);
        }))
    }
}

impl Render for ExternalResults {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kind = self.kind;
        let holding = self.pending || self.pass.settling;
        let held = self.limit.unwrap_or(SEARCH_LIMIT as usize);
        let results = self.pass.results.clone();
        let mut sections: Vec<AnyElement> = Vec::new();
        for result in &results {
            let all: Vec<&ExternalSearchItem> = result
                .items
                .iter()
                .filter(|item| kind.is_none_or(|kind| item.kind == kind))
                .collect();
            if all.is_empty() {
                continue;
            }
            let shown = &all[..all.len().min(self.limit.unwrap_or(all.len()))];
            let waiting = if holding { held.saturating_sub(shown.len()) } else { 0 };
            sections.push(self.section(result, shown, waiting, window, cx));
        }
        if sections.is_empty() && holding {
            // Tant qu'aucune extension n'a répondu, un squelette tient la place.
            let name = SharedString::from("search-external.searching");
            let cells = (0..held).map(|index| waiting_cell(&name, index, self.width)).collect();
            return div()
                .mt(px(40.0))
                .children(bench::probe(name.clone()))
                .child(
                    div()
                        .mb(px(12.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .text_scale(theme::TEXT_SM)
                        .text_color(theme::palette().text_tertiary)
                        .child(i18n::tr("search:externalSearching")),
                )
                .child(grid_of(cells));
        }
        div().children(sections)
    }
}

/// Ce que la bibliothèque a déjà rendu pour cette recherche (titre, année) : jamais proposé deux fois.
pub fn twins(cards: &[tentacle_client::CardModel]) -> Vec<LibraryTwin> {
    cards
        .iter()
        .map(|card| LibraryTwin {
            name: card.item.name.clone(),
            year: card.item.production_year.map(f64::from),
        })
        .collect()
}

/// Rien ne se demande sans serveur ni saisie : la page n'instancie la recherche qu'au besoin.
pub fn wanted(tab_key: &str) -> bool {
    matches!(tab_key, "all" | "movies" | "series")
}

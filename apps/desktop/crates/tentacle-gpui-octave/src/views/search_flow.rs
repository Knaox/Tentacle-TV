//! Le DÉROULÉ d'une recherche validée avec l'extension de musique — `useOctaveSearch`, `useRevealedResults` : la
//! bibliothèque et l'extension partent ENSEMBLE ; la page se montre d'un coup quand la bibliothèque a répondu et que
//! l'extension a une page SÛRE (jamais une page provisoire) — ou, si elle tarde au-delà de `REVEAL_CAP_MS`, la
//! bibliothèque seule, la section de l'extension gardant sa place (« D'autres résultats arrivent ») jusqu'à sa page
//! sûre. Les pages suivantes de l'extension arrivent d'elles-mêmes ; le MOTEUR les fusionne (la bibliothèque gagne)
//! et met la page en page. Sans extension (ou en direct), la page est celle de la bibliothèque, aussitôt.

use std::time::{Duration, Instant};

use gpui::{Context, Task};
use serde_json::Value;
use tentacle_gpui_kit::engine;

use super::search::SearchView;
use crate::data::search_external::{self, Layout};

#[derive(Default)]
pub struct Flow {
    /// L'extension a dit si elle sert la musique hors bibliothèque (`serves`).
    known: bool,
    serves: bool,
    pages: Vec<Value>,
    /// Plus rien ne viendra de l'extension (finie, en échec, ou absente).
    finished: bool,
    failed: bool,
    /// Ce que la page montre ; `None` : rien encore (l'attente).
    pub layout: Option<Layout>,
    /// La section de l'extension n'est pas encore montrée : sa place est gardée.
    pub external_pending: bool,
    /// La dernière mise en page demandée : une réponse plus ancienne est jetée.
    generation: u64,
    /// Les premiers titres ont été annoncés à l'extension (une fois par recherche).
    announced: bool,
    started: Option<Instant>,
    _tasks: Vec<Task<()>>,
}

/// Lance la recherche de l'extension à côté de celle de la bibliothèque (déjà partie), et la limite d'attente.
pub fn start(view: &mut SearchView, query: String, cx: &mut Context<SearchView>) {
    view.flow.started = Some(Instant::now());
    let client = engine::client(cx);
    let pages = cx.spawn(async move |view, cx| {
        let serves = search_external::serves(&client).await;
        let going = view.update(cx, |view, cx| {
            view.flow.known = true;
            view.flow.serves = serves;
            view.flow.finished = !serves;
            relayout(view, cx);
        });
        if going.is_err() || !serves {
            return;
        }
        let mut cursor: Option<String> = None;
        loop {
            let page = search_external::page(&client, &query, cursor.as_deref()).await;
            let next = view.update(cx, |view, cx| {
                let flow = &mut view.flow;
                let next = match page {
                    Ok(page) if page.is_object() => {
                        flow.pages.push(page);
                        search_external::next_cursor(&flow.pages)
                    }
                    // `null` : rien à demander (frappe trop courte) — la section n'a rien à montrer.
                    Ok(_) => None,
                    Err(_) => {
                        flow.failed = true;
                        None
                    }
                };
                flow.finished = next.is_none();
                relayout(view, cx);
                next
            });
            match next {
                Ok(Some(next)) => cursor = Some(next),
                _ => break,
            }
        }
    });
    let cap = cx.spawn(async move |view, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(search_external::REVEAL_CAP_MS))
            .await;
        let _ = view.update(cx, relayout);
    });
    view.flow._tasks = vec![pages, cap];
}

/// La bibliothèque a répondu (ou un rendu le constate) : la page se met en page si elle peut se montrer.
pub fn library_ready(view: &mut SearchView, cx: &mut Context<SearchView>) {
    if view.flow.layout.is_none() && view.flow.generation == 0 {
        relayout(view, cx);
    }
}

/// Remet la page en page d'après ce qui est arrivé (`revealDecision`).
fn relayout(view: &mut SearchView, cx: &mut Context<SearchView>) {
    let Some(library) = view.found.get().map(|found| found.raw.clone()) else {
        return;
    };
    let flow = &mut view.flow;
    let late = flow
        .started
        .is_some_and(|at| at.elapsed() >= Duration::from_millis(search_external::REVEAL_CAP_MS));
    // L'extension n'a encore rien dit (ou rien de sûr) : on attend, jusqu'à la limite.
    let waiting = !flow.known || (flow.serves && flow.pages.is_empty() && !flow.finished);
    if waiting && !late && flow.layout.is_none() {
        return;
    }
    flow.generation += 1;
    let (generation, pages, serves, failed) = (flow.generation, flow.pages.clone(), flow.serves, flow.failed);
    let finished = flow.finished;
    let client = engine::client(cx);
    let task = cx.spawn(async move |view, cx| {
        let merged = if serves && !pages.is_empty() {
            search_external::merge(&client, &pages, &library)
                .await
                .unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        let showable = !merged.is_null() && search_external::showable(&merged, failed);
        let announce = if showable {
            search_external::to_announce(&merged)
        } else {
            Vec::new()
        };
        let external = if showable { merged } else { Value::Null };
        let Ok(layout) = search_external::layout(&client, &library, &external).await else {
            return;
        };
        let _ = view.update(cx, |view, cx| {
            if view.flow.generation != generation {
                return;
            }
            // La place de l'extension reste gardée tant qu'elle peut encore donner une page sûre.
            view.flow.external_pending = serves && !showable && !(finished || failed);
            view.flow.layout = Some(layout);
            cx.notify();
            // L'extension prépare la lecture des premiers titres (la recherche est validée).
            if !announce.is_empty() && !view.flow.announced {
                view.flow.announced = true;
                let client = engine::client(cx);
                cx.spawn(async move |_, _| search_external::announce(&client, announce).await)
                    .detach();
            }
        });
    });
    flow._tasks.push(task);
}

//! LA RECHERCHE D'OCTAVE, tenue par le moteur : une question, une vue qui avance d'elle-même.
//!
//! - `octave.searchView` rend la recherche validée telle qu'elle se montre MAINTENANT ; ses suites arrivent par
//!   `octave.searchChanged` (la bibliothèque, les pages de l'extension, une sorte demandée seule), toujours la vue entière ;
//! - `octave.searchArtwork` demande à l'écran de préparer des pochettes ; il répond `octave.searchArtReady`, ou le budget
//!   passe : une image en retard ne retient pas les résultats ;
//! - `octave.searchSuggest` propose pendant la frappe, tout de suite d'après ce qu'on sait, puis par `octave.searchSuggested` ;
//! - `octave.searchHome` est la page avant d'avoir cherché ; `searchRemember` et `searchForget` tiennent l'historique ;
//! - les écoutes nées d'une recherche se notent seules (`listens.rs`).
//!
//! `reveal.rs` dit quand montrer, `run.rs` tient une recherche, `shown.rs` la met en page, `read.rs` la lit.

mod cards;
pub mod history;
#[cfg(test)]
mod history_tests;
mod home;
pub(in crate::octave) mod link;
pub(crate) mod listens;
mod moods;
mod pages;
#[cfg(test)]
mod parity_tests;
mod read;
mod reveal;
mod run;
mod shown;
mod suggest;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::entity::visits::owner_here;
use crate::octave::rows;
use crate::text::js_trim;
use run::{Run, Step};

pub use cards::{ListenedAlbum, ListenedCard};
pub use home::{SearchHomeView, search_home};
pub use shown::{EntityRef, SearchPlaylist, SearchTop, SearchView};
pub use suggest::{SuggestTold, suggest};

/// Les recherches gardées : revenir sur la précédente la montre telle quelle.
const KEPT: usize = 6;
/// Au-delà, une recherche rouverte se relit derrière ce qu'elle montre.
const FRESH_MS: i64 = 60_000;

/// Une recherche validée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSearchAsk")]
pub struct SearchAsk {
    pub q: String,
    /// « tracks », « albums », « artists », « playlists » : une seule sorte ; sinon tout.
    #[serde(default)]
    pub filter: Option<String>,
    /// La langue de l'interface (les ambiances).
    #[serde(default)]
    pub lang: String,
}

#[derive(Default)]
struct Desk {
    runs: VecDeque<Run>,
    last: u32,
    /// À qui sont ces recherches ; `None` : la séance n'était pas encore relue.
    owner: Option<String>,
}

impl Desk {
    fn run(&mut self, id: u32) -> Option<&mut Run> {
        self.runs.iter_mut().find(|run| run.id == id)
    }
}

/// Lit ou change une recherche encore gardée.
fn with_run<T>(context: &CoreContext, id: u32, work: impl FnOnce(&mut Run) -> T) -> Option<T> {
    context.with_state(|desk: &mut Desk| desk.run(id).map(work))
}

/// Une nouvelle est entrée : ce qui se montre, ce qui est à demander.
fn advance(context: &CoreContext, id: u32) {
    let Some(step) = with_run(context, id, Run::step) else {
        return;
    };
    let Step { art, announce, views } = step;
    for ask in art {
        let (task, section) = (context.clone(), ask.section.clone());
        context
            .timers
            .after(u64::from(reveal::ART_BUDGET_MS), move || art_ready(&task, id, &section));
        context.events.emit(&Event::Octave(OctaveEvent::SearchArtwork {
            run: id,
            section: ask.section,
            urls: ask.urls,
            budget_ms: reveal::ART_BUDGET_MS,
        }));
    }
    if !announce.is_empty() {
        read::announce(context, announce);
    }
    for view in views {
        let view = Box::new(view);
        context.events.emit(&Event::Octave(OctaveEvent::SearchChanged { view }));
    }
}

/// L'écran a préparé ces pochettes, ou leur temps est passé.
pub fn art_ready(context: &CoreContext, id: u32, section: &str) {
    if with_run(context, id, |run| run.art_ready(section)).is_some() {
        advance(context, id);
    }
}

/// Une recherche validée, telle qu'elle se montre maintenant ; elle part si elle est neuve.
pub fn search_view(context: &CoreContext, ask: &SearchAsk) -> SearchView {
    let q = js_trim(&ask.q);
    let filter = shown::filter_of(ask.filter.as_deref());
    if q.is_empty() {
        return SearchView {
            filter: filter.to_owned(),
            lang: ask.lang.clone(),
            ..SearchView::default()
        };
    }
    let now = context.now_ms();
    let library = rows::library_mark(context);
    let (id, starts, stale, needs_kind, view) = context.with_state(|desk: &mut Desk| {
        let known = desk.runs.iter().position(|run| run.q == q && run.lang == ask.lang);
        let starts = known.is_none();
        let mut run = known.and_then(|at| desk.runs.remove(at)).unwrap_or_else(|| {
            desk.last += 1;
            Run::new(desk.last, q, &ask.lang)
        });
        let stale = !starts && run.link.is_none() && (run.library_mark != library || now - run.read_at >= FRESH_MS);
        if starts || stale {
            run.read_at = now;
            run.library_mark = library;
        }
        if starts && link::find(q).is_some() {
            run.link = Some("reading");
        }
        let needs_kind = run.link.is_none() && filter != shown::ALL && !run.kinds.contains_key(filter);
        if needs_kind {
            run.kinds.insert(filter, pages::Pages::default());
        }
        let view = run.asked(filter);
        let id = run.id;
        desk.runs.push_front(run);
        desk.runs.truncate(KEPT);
        (id, starts, stale, needs_kind, view)
    });
    if starts {
        read::start(context, id);
    } else if stale {
        read::again(context, id);
    }
    // Une lecture entière vient de partir avec elle.
    if needs_kind && !starts && !stale {
        read::kind(context, id, filter);
    }
    view
}

/// Une autre séance : ni ses recherches, ni son historique. La première séance du lancement garde ce qui l'attendait (un titre
/// partagé vers l'app fermée se cherche déjà).
pub(crate) fn forget_account(context: &CoreContext) {
    let owner = owner_here(context);
    context.with_state(|desk: &mut Desk| {
        if desk.owner.is_some() && desk.owner != owner {
            desk.runs.clear();
        }
        desk.owner = owner;
    });
    history::forget_account(context);
    suggest::forget(context);
    home::forget(context);
}

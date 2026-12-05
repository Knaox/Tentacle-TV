//! La rubrique de la page d'une playlist, VIVANTE (S1205) : ce que la page demande par la porte
//! (`octave.pageSuggestions`), la demande au serveur quand le bas de la page va être vu, et le titre touché dans
//! la rubrique. Les règles sont dans `page.rs` ; ici, l'état, le serveur et les évènements.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::page::{self, PageView, Tap};
use super::run::{check, conditions, continuous_on, tracks_of};
use super::tail::{self, playlist_of};
use super::{ContinuationState, SuggestionsRequest};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::net::{self, MusicCall};
use crate::octave::player::actions::queue_gesture;
use crate::octave::player::start::start_item;
use crate::octave::player::{Cause, Effect};
use crate::octave::queue::{QueueGesture, QueueState};
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// Ce que la page d'une playlist demande pour sa rubrique « Suggestions pour la suite ».
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct PageSuggestionsAsk {
    pub playlist_id: String,
    /// Les clés des titres de la playlist, dans l'ordre affiché : les graines et les exclusions de la demande.
    pub keys: Vec<String>,
    /// Le bas de la page va être vu : la demande peut partir (une fois ; sinon l'état seul se lit).
    pub near: bool,
}

/// La rubrique à montrer.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PageSuggestionsTold {
    /// Les titres, dans l'ordre où ils se liront après la playlist ; vide : pas de rubrique.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    /// La clé du titre de la rubrique que la lecture joue.
    pub current_key: Option<String>,
    /// Ce sont les titres de la file en cours (sinon : ceux que la page a demandés).
    pub from_queue: bool,
    /// Une demande est en vol : la rubrique arrive.
    pub loading: bool,
}

fn told(q: &QueueState, state: &ContinuationState, view: &PageView<'_>, playlist_id: &str) -> PageSuggestionsTold {
    let from_here = playlist_of(q) == Some(playlist_id);
    let page_busy = state.pages.get(playlist_id).is_some_and(|page| page.in_flight);
    let loading = *view == PageView::Missing && (page_busy || (from_here && state.in_flight));
    match view {
        PageView::FromQueue(lot) => PageSuggestionsTold {
            tracks: tail::tracks_of(lot),
            current_key: q
                .at_cursor()
                .filter(|current| lot.iter().any(|item| item.uid == current.uid))
                .map(|current| current.track.key().to_owned()),
            from_queue: true,
            loading,
        },
        PageView::FromPage(tracks) => PageSuggestionsTold {
            tracks: tracks.to_vec(),
            ..PageSuggestionsTold::default()
        },
        PageView::Hidden | PageView::Missing => PageSuggestionsTold {
            loading,
            ..PageSuggestionsTold::default()
        },
    }
}

/// `octave.pageSuggestions` : la rubrique de cette page ; `near` fait partir la demande si elle est due.
pub async fn page_suggestions(context: &CoreContext, ask: PageSuggestionsAsk) -> PageSuggestionsTold {
    let when = conditions(context, continuous_on(context).await);
    let now_ms = context.now_ms() as f64;
    let id = ask.playlist_id.as_str();
    let (answer, request) = context.with_state(|octave: &mut OctaveState| {
        let (q, state) = (&octave.queue, &octave.continuation);
        let request = ask
            .near
            .then(|| page::page_due(q, state, when, id, &ask.keys, now_ms))
            .flatten();
        if request.is_some() {
            octave.continuation.pages.entry(id.to_owned()).or_default().in_flight = true;
        }
        let (q, state) = (&octave.queue, &octave.continuation);
        (told(q, state, &page::page_view(q, state, when, id), id), request)
    });
    if let Some(request) = request {
        let (background, playlist_id) = (context.clone(), ask.playlist_id.clone());
        context
            .tasks
            .spawn(async move { fetch_page(background, playlist_id, request).await });
    }
    answer
}

/// La demande de la page : sa réponse devient le lot de la page, que la file de cette playlist adopte.
async fn fetch_page(context: CoreContext, playlist_id: String, ask: SuggestionsRequest) {
    let call = MusicCall::Suggestions { body: json!(ask) };
    let tracks = net::run(&context, call)
        .await
        .map(|answer| tracks_of(&answer))
        .unwrap_or_default();
    let now_ms = context.now_ms() as f64;
    context.with_state(|octave: &mut OctaveState| {
        let state = &mut octave.continuation;
        state.offered.extend(tracks.iter().map(|track| track.key().to_owned()));
        let page = state.pages.entry(playlist_id.clone()).or_default();
        page.in_flight = false;
        if tracks.is_empty() {
            // Rien pour cette playlist : pas de rubrique, et pas de nouvelle demande avant un moment.
            page.dry_at_ms = Some(now_ms);
        } else {
            page.dry_at_ms = None;
            page.tracks = tracks;
        }
    });
    context
        .events
        .emit(&Event::Octave(OctaveEvent::PageSuggestionsChanged { playlist_id }));
    check(&context);
}

/// Un titre touché dans la rubrique (`player` › `playSuggestion`) : la lecture y passe, la suite continue.
pub fn play_suggestion(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    (playlist_id, key): (&str, &str),
    tracks: &[TrackRef],
    draw: &mut dyn FnMut() -> f64,
    now_ms: f64,
) {
    let tapped = {
        let OctaveState {
            queue,
            continuation,
            uids,
            book,
            ..
        } = octave;
        page::tap(queue, continuation, playlist_id, key, tracks, uids, book)
    };
    match tapped {
        Some(Tap::Jump(uid)) => {
            queue_gesture(octave, fx, &QueueGesture::JumpTo { uid }, draw, now_ms);
        }
        Some(Tap::Launch(queue, lot)) => {
            octave.player.failures = 0;
            octave.continuation.lots.push(lot);
            start_item(octave, fx, Some(queue), 0.0, Cause::Chosen, "play", now_ms);
        }
        None => {}
    }
}

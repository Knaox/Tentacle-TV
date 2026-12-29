//! LES SUGGESTIONS pendant la frappe (`useOctaveSuggestions`) : la règle est `pages/suggestions.rs`. Une lettre de plus filtre
//! tout de suite ce qu'on sait déjà ; la bibliothèque et l'extension répondent ensuite, chacune à son heure. Une rafale de
//! lettres ne fait partir qu'une demande, et la réponse d'une frappe dépassée est oubliée.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::{history, link, read::library_text};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::extension::{browse, music_extension};
use crate::octave::net::{self, MusicCall};
use crate::octave::pages::suggestions::build_suggestions;
use crate::octave::playability::track_playability;
use crate::octave::search_history_device::RECENT_QUERIES_SHOWN;
use crate::octave::track::Track;
use crate::text::js_trim;

/// Le temps de laisser finir une lettre tapée d'un trait.
const DEBOUNCE_MS: u64 = 90;
const LIBRARY_LIMIT: u32 = 6;
const EXTENSION_LIMIT: u32 = 8;

#[derive(Default)]
struct Typing {
    turn: u64,
    draft: String,
    library: Vec<Value>,
    extension: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSuggestTold")]
pub struct SuggestTold {
    pub draft: String,
    /// `{ id, kind, text, title, subtitle, unplayable? }` : `kind` « recent », « artist », « track », « album ».
    #[ts(type = "Array<Record<string, unknown>>")]
    pub suggestions: Vec<Value>,
    /// Un lien de titre partagé, collé : il se valide de lui-même.
    pub link: bool,
}

pub(super) fn forget(context: &CoreContext) {
    context.with_state(|typing: &mut Typing| {
        *typing = Typing {
            turn: typing.turn + 1,
            ..Typing::default()
        };
    });
}

async fn told(context: &CoreContext, draft: &str) -> SuggestTold {
    let history = history::shown(context).await;
    let recents = history
        .queries
        .into_iter()
        .take(RECENT_QUERIES_SHOWN)
        .map(|entry| entry.text);
    let recents: Vec<String> = recents.collect();
    let sources = context.read_state(|typing: &Typing| [&typing.library[..], &typing.extension[..]].concat());
    SuggestTold {
        suggestions: build_suggestions(draft, &recents, &sources),
        link: link::find(draft).is_some(),
        draft: draft.to_owned(),
    }
}

/// Ce que la frappe propose, d'après ce qu'on sait déjà ; la suite par `octave.searchSuggested`.
pub async fn suggest(context: &CoreContext, draft: &str) -> SuggestTold {
    let q = library_text(draft);
    let turn = context.with_state(|typing: &mut Typing| {
        typing.turn += 1;
        draft.clone_into(&mut typing.draft);
        if q.is_empty() {
            (typing.library, typing.extension) = Default::default();
        }
        typing.turn
    });
    let now = told(context, draft).await;
    if q.is_empty() || now.link {
        return now;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(DEBOUNCE_MS).await;
        if !current(&task, turn) {
            return;
        }
        let (other, typed) = (task.clone(), q.clone());
        task.tasks.spawn(async move {
            let found = from_extension(&other, &typed).await;
            arrived(&other, turn, |typing| typing.extension = found).await;
        });
        let found = from_library(&task, q).await;
        arrived(&task, turn, |typing| typing.library = found).await;
    });
    now
}

fn current(context: &CoreContext, turn: u64) -> bool {
    context.read_state(|typing: &Typing| typing.turn == turn)
}

/// Une source a répondu à la frappe d'à présent : la liste se redit, si elle change.
async fn arrived(context: &CoreContext, turn: u64, put: impl FnOnce(&mut Typing)) {
    if !current(context, turn) {
        return;
    }
    let draft = context.read_state(|typing: &Typing| typing.draft.clone());
    let before = told(context, &draft).await;
    context.with_state(put);
    let now = told(context, &draft).await;
    if now != before && current(context, turn) {
        context
            .events
            .emit(&Event::Octave(OctaveEvent::SearchSuggested { told: now }));
    }
}

async fn from_library(context: &CoreContext, q: String) -> Vec<Value> {
    let limit = json!(LIBRARY_LIMIT);
    let Ok(found) = net::run(context, MusicCall::Search { q, limit }).await else {
        return Vec::new();
    };
    let rows = |name: &str| found[name].as_array().cloned().unwrap_or_default();
    let named = |kind: &str, item: &Value| json!({ "kind": kind, "title": item["title"], "subtitle": item["artists"][0]["name"] });
    let artists = rows("artists")
        .into_iter()
        .map(|artist| json!({ "kind": "artist", "title": artist["name"], "subtitle": null }));
    let tracks = rows("tracks").into_iter().map(|track| named("track", &track));
    let albums = rows("albums").into_iter().map(|album| named("album", &album));
    artists.chain(tracks).chain(albums).collect()
}

/// Un titre que l'extension sait illisible le dit.
fn marked(mut suggestion: Value) -> Value {
    if suggestion["kind"] == "track" {
        let Some(fields) = suggestion.as_object() else {
            return suggestion;
        };
        let playability = track_playability(&Track(fields.clone()));
        if playability.greyed {
            suggestion["unplayable"] = json!(playability.reason.unwrap_or("other"));
        }
    }
    suggestion
}

async fn from_extension(context: &CoreContext, q: &str) -> Vec<Value> {
    if !context.capabilities.server_has("music.suggest") {
        return Vec::new();
    }
    let Some(provider) = music_extension(context).await else {
        return Vec::new();
    };
    match browse::suggestions(context, &provider, js_trim(q), EXTENSION_LIMIT).await {
        Value::Array(list) => list.into_iter().map(marked).collect(),
        _ => Vec::new(),
    }
}

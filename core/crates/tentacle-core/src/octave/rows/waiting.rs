//! LES ATTENTES D'UNE LISTE que la bibliothèque a déjà (`octave.waitingOwned`) : un titre ajouté d'ailleurs, dont l'extension
//! tient encore l'opération, se montre comme celui de la bibliothèque dès qu'elle l'a (« Jellyfin fait foi »,
//! `libraryFirst.ts`).
//!
//! Un écran demande pour SA liste ; ses attentes viennent de la dernière réponse de l'extension (`extensionRows › pending`),
//! dont seul ce qui sert à les reconnaître est gardé : un compte peut en avoir neuf mille.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::owned::{ask, track_query};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::ExtensionCall;

/// Une page n'en montre pas plus de reconnues d'un coup (`MAX_TRACKS`).
const MAX: usize = 200;
/// Les titres likés, parmi les listes.
pub const LIKED: &str = "liked";

struct Waiting {
    list: String,
    query: Value,
}

/// Ce que le compte attend, à la dernière réponse de l'extension ; `None` : jamais lu.
#[derive(Default)]
struct WaitingState(Option<Vec<Waiting>>, HashMap<String, usize>);

/// Le plus long qu'une playlist attend de savoir combien de ses ajouts l'extension tient encore.
const COUNTS_PATIENCE_MS: u64 = 400;

/// Combien d'ajouts chaque playlist attend encore (`playlistTrackTotal`).
pub(super) fn counts(context: &CoreContext) -> HashMap<String, usize> {
    context.read_state(|state: &WaitingState| state.1.clone())
}

/// Avant de rendre des playlists : leurs attentes, si elles ne sont pas sues. Une extension lente ne retient pas la page ;
/// sa réponse, quand elle vient, fait relire les playlists.
pub(super) async fn known(context: &CoreContext) {
    let read = |context: &CoreContext| context.read_state(|state: &WaitingState| state.0.is_some());
    if read(context) {
        return;
    }
    let task = context.clone();
    let asked = context.tasks.spawn(async move {
        let _ = Box::pin(super::extension_rows(&task, ExtensionCall::Pending)).await;
    });
    let mut waited = 0;
    while !asked.is_finished() && waited < COUNTS_PATIENCE_MS {
        context.timers.wait(20).await;
        waited += 20;
    }
    if !asked.is_finished() {
        let late = context.clone();
        context.tasks.spawn(async move {
            while !asked.is_finished() {
                late.timers.wait(200).await;
            }
            if !counts(&late).is_empty() {
                crate::freshness::stale::say_changed(&late, &[crate::freshness::Subject::MusicPlaylists]);
            }
        });
    }
}

/// Un titre attendu, et celui de la bibliothèque qui l'est.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveWaitingOwned")]
pub struct WaitingOwned {
    pub key: String,
    #[ts(type = "Record<string, unknown>")]
    pub track: Value,
}

fn list_of(item: &Value) -> Option<String> {
    match item["kind"].as_str()? {
        "like" => Some(LIKED.to_owned()),
        _ => item["playlistId"].as_str().map(str::to_owned),
    }
}

pub(super) fn remember(context: &CoreContext, answer: &Value) {
    let items = answer["items"].as_array().into_iter().flatten();
    let waiting: Vec<Waiting> = items
        .filter(|item| item["track"]["jellyfinId"].is_null() && item["track"]["key"].is_string())
        .filter_map(|item| {
            Some(Waiting {
                list: list_of(item)?,
                query: track_query(&item["track"]),
            })
        })
        .collect();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for item in answer["items"].as_array().into_iter().flatten() {
        if let (Some("playlistAdd"), Some(playlist)) = (item["kind"].as_str(), item["playlistId"].as_str()) {
            *counts.entry(playlist.to_owned()).or_default() += 1;
        }
    }
    context.with_state(|state: &mut WaitingState| (state.0, state.1) = (Some(waiting), counts));
    // Un titre gardé sous sa clé d'hier se reconnaît sous celle d'aujourd'hui.
    let items = answer["items"].as_array().map(Vec::as_slice).unwrap_or_default();
    crate::octave::offline::book::learn_renames(context, items);
}

/// Ce que la bibliothèque ou le compte a changé : à redemander.
pub(crate) fn forget(context: &CoreContext) {
    // Les comptes d'avant restent montrés jusqu'à la prochaine réponse : une carte ne perd pas ses titres un instant.
    context.with_state(|state: &mut WaitingState| state.0 = None);
}

/// Un autre compte : ses attentes ne sont pas celles d'avant.
pub(super) fn forget_all(context: &CoreContext) {
    context.with_state(|state: &mut WaitingState| *state = WaitingState::default());
}

/// Les attentes de cette liste que la bibliothèque a déjà ; rien : aucune, ou un serveur qui ne sait pas le dire.
pub async fn waiting_owned(context: &CoreContext, list: &str) -> Result<Vec<WaitingOwned>, Refusal> {
    if context.read_state(|state: &WaitingState| state.0.is_none()) {
        super::extension_rows(context, ExtensionCall::Pending).await?;
    }
    let queries: Vec<Value> = context.read_state(|state: &WaitingState| {
        let all = state.0.as_deref().unwrap_or_default();
        let mine = all.iter().filter(|waiting| waiting.list == list);
        mine.take(MAX).map(|waiting| waiting.query.clone()).collect()
    });
    let request = (!queries.is_empty()).then(|| json!({ "tracks": queries, "albums": [] }));
    let mut owned = ask(context, request).await.tracks;
    super::dress::dress_tracks(context, owned.values_mut());
    let mut told: Vec<WaitingOwned> = owned
        .into_iter()
        .map(|(key, track)| WaitingOwned { key, track })
        .collect();
    told.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(told)
}

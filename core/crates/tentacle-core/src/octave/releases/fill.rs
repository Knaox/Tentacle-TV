//! VERSER dans une playlist ce que l'import par lien ne prend pas (`playlistFill.ts`, `useImportInto.ts`) : un ALBUM, ou les
//! FICHIERS qu'on vient d'envoyer. Une playlist neuve, ou une existante, à la fin ; les titres dans l'ordre.
//!
//! Chaque titre prend la place qu'il aura : ceux de la bibliothèque entrent par suites, d'une requête ; un titre d'ailleurs,
//! par l'extension, « en attente » jusqu'à son arrivée. Les places croissantes tiennent l'ordre, pendant l'attente et après.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::model::playlist_order;
use super::state::{Flow, Releases, change};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness;
use crate::octave::door::{ExtensionCall, extension_answer};
use crate::octave::net::{self, MusicCall};
use crate::octave::rows;

/// La création et l'ajout en acceptent autant au plus par requête.
const BATCH: usize = 500;

/// Où vont les titres.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveImportTarget")]
pub enum IntoTarget {
    /// Une playlist neuve : le nom choisi, sinon celui de l'album, sinon `fallback_name`.
    New {
        #[serde(default)]
        name: Option<String>,
        fallback_name: String,
    },
    Existing {
        playlist_id: String,
        name: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveFillResult")]
pub struct FillResult {
    pub playlist_id: String,
    pub name: String,
    /// Titres entrés, ceux qui attendent la bibliothèque compris.
    pub added: usize,
    pub pending: usize,
    /// Refusés par l'extension : l'ajout s'arrête au premier refus (quota, droits).
    pub refused: usize,
    /// Pourquoi, s'il y en a.
    pub refusal: Option<String>,
}

/// Une musique qui entre dans une playlist, telle que la feuille la montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveIntoView")]
pub struct Into {
    /// `album` ou `files`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub source: crate::wire::FixedStr,
    /// `files` (l'envoi) · `paused` · `filling` · `done` · `failed`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: crate::wire::FixedStr,
    /// Le nom connu de ce qui entre.
    pub label: Option<String>,
    pub result: Option<FillResult>,
    /// `empty`, `network`, `failed`, ou le refus de l'envoi.
    pub failure: Option<String>,
}

impl Into {
    pub(super) fn at(source: &'static str, phase: &'static str, label: Option<String>) -> Self {
        Self {
            source,
            phase,
            label,
            result: None,
            failure: None,
        }
    }

    fn failed(self, failure: &str) -> Self {
        Self {
            phase: "failed",
            failure: Some(failure.to_owned()),
            ..self
        }
    }

    pub(super) fn running(&self) -> bool {
        matches!(self.phase, "files" | "filling")
    }

    pub(super) fn ended(&self) -> bool {
        matches!(self.phase, "done" | "failed")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Library(String),
    External(String),
}

/// Les titres d'un album : ceux de la bibliothèque, et ceux que l'extension sait ajouter.
pub(super) fn items_of(album: &Value, adds: impl Fn(&Value) -> bool) -> Vec<Item> {
    let tracks = album["tracks"].as_array().into_iter().flatten();
    tracks
        .filter_map(|track| {
            let own = track["jellyfinId"]
                .as_str()
                .filter(|_| track["availability"] == "library");
            match (own, track["external"]["id"].as_str()) {
                (Some(id), _) => Some(Item::Library(id.to_owned())),
                (None, Some(id)) if adds(track) => Some(Item::External(id.to_owned())),
                _ => None,
            }
        })
        .collect()
}

/// Une suite de titres de la bibliothèque (une requête), ou un titre d'ailleurs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Run {
    Library(Vec<String>),
    External(String),
}

pub(super) fn runs_of(items: Vec<Item>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for item in items {
        match (item, runs.last_mut()) {
            (Item::Library(id), Some(Run::Library(ids))) if ids.len() < BATCH => ids.push(id),
            (Item::Library(id), _) => runs.push(Run::Library(vec![id])),
            (Item::External(id), _) => runs.push(Run::External(id)),
        }
    }
    runs
}

fn length(run: &Run) -> usize {
    match run {
        Run::Library(ids) => ids.len(),
        Run::External(_) => 1,
    }
}

fn named(detail: &Value, field: &str) -> Result<String, Refusal> {
    detail[field]
        .as_str()
        .map(str::to_owned)
        .ok_or(Refusal("server_unreadable"))
}

#[allow(clippy::cast_precision_loss)]
async fn fill(
    context: &CoreContext,
    target: &IntoTarget,
    items: Vec<Item>,
    label: Option<&str>,
) -> Result<FillResult, Refusal> {
    let mut runs = runs_of(items);
    let (mut told, mut at) = match target {
        IntoTarget::New { name, fallback_name } => {
            let chosen = name.as_deref().map(str::trim).filter(|name| !name.is_empty());
            let name = chosen
                .or(label.filter(|label| !label.is_empty()))
                .unwrap_or(fallback_name);
            // La première suite part avec la création : une requête de moins.
            let first = match runs.first() {
                Some(Run::Library(_)) => match runs.remove(0) {
                    Run::Library(ids) => ids,
                    Run::External(_) => Vec::new(),
                },
                _ => Vec::new(),
            };
            let count = first.len();
            let call = MusicCall::CreatePlaylist {
                name: name.to_owned(),
                item_ids: first,
            };
            let detail = net::run(context, call).await?;
            let told = FillResult {
                playlist_id: named(&detail, "jellyfinId")?,
                name: named(&detail, "name")?,
                added: count,
                pending: 0,
                refused: 0,
                refusal: None,
            };
            (told, count)
        }
        IntoTarget::Existing { playlist_id, .. } => {
            let call = MusicCall::Playlist {
                id: playlist_id.clone(),
            };
            let detail = net::run(context, call).await?;
            let told = FillResult {
                playlist_id: playlist_id.clone(),
                name: named(&detail, "name")?,
                added: 0,
                pending: 0,
                refused: 0,
                refusal: None,
            };
            (told, detail["entries"].as_array().map_or(0, Vec::len))
        }
    };
    for (index, run) in runs.iter().enumerate() {
        match run {
            Run::Library(ids) => {
                let call = MusicCall::InsertEntries {
                    id: told.playlist_id.clone(),
                    item_ids: ids.clone(),
                    position: Some(at as f64),
                    // Une suite posée à SA place : la tête est imposée, jamais le réglage « nouveaux titres en bas ».
                    place: (at == 0).then(|| "top".to_owned()),
                };
                net::run(context, call).await?;
            }
            Run::External(id) => {
                let call = ExtensionCall::PlaylistAdd {
                    external_id: id.clone(),
                    playlist_id: told.playlist_id.clone(),
                    position: json!(at),
                    duplicate: false,
                };
                let outcome = extension_answer(context, call).await?;
                if outcome["ok"] != true {
                    told.refused = runs[index..].iter().map(length).sum();
                    told.refusal = Some(outcome["reason"].as_str().unwrap_or("failed").to_owned());
                    return Ok(told);
                }
                told.pending += usize::from(outcome["state"] == "pending");
            }
        }
        at += length(run);
        told.added += length(run);
    }
    Ok(told)
}

/// Verse, et dit la fin. Rien n'est entré : un échec, jamais une playlist vide annoncée « prête ».
async fn pour(context: &CoreContext, target: &IntoTarget, items: Vec<Item>, state: Into) -> Into {
    if items.is_empty() {
        return state.failed("empty");
    }
    let told = fill(context, target, items, state.label.as_deref()).await;
    freshness::music::import_ended(context);
    match told {
        Ok(result) if result.added == 0 => {
            let failure = result.refusal.clone().unwrap_or_else(|| "failed".to_owned());
            Into {
                result: Some(result),
                ..state.failed(&failure)
            }
        }
        Ok(result) => Into {
            phase: "done",
            result: Some(result),
            ..state
        },
        Err(_) => state.failed("network"),
    }
}

/// Un album, de la bibliothèque ou de l'extension, avec ses titres.
pub(super) async fn album(context: &CoreContext, album: &Value, target: &IntoTarget, plugin: Option<&str>) {
    let state = Into::at("album", "filling", album["title"].as_str().map(str::to_owned));
    let external = album["external"]["id"].as_str().map(str::to_owned);
    let own = album["jellyfinId"]
        .as_str()
        .filter(|_| !album["key"].as_str().unwrap_or_default().starts_with("ext:"));
    let full = match (own, external) {
        (Some(id), _) => net::run(context, MusicCall::Album { id: id.to_owned() }).await,
        (None, Some(id)) => rows::extension_rows(context, ExtensionCall::Album { id }).await,
        (None, None) => Ok(Value::Null),
    };
    let ended = match full {
        Ok(full) => {
            let adds = |track: &Value| plugin.is_some() && track["external"]["pluginId"].as_str() == plugin;
            pour(context, target, items_of(&full, adds), state).await
        }
        Err(_) => state.failed("network"),
    };
    change(context, |releases| releases.into = Some(ended));
}

/// Les fichiers sont arrivés (ou se sont arrêtés) : leurs titres entrent dans la playlist, album par album.
pub(super) async fn after_files(context: &CoreContext, flow: Flow, target: &IntoTarget) {
    if flow.phase == "paused" {
        return change(context, |state| state.into = Some(Into::at("files", "paused", None)));
    }
    let job = flow.job.clone().unwrap_or(Value::Null);
    if flow.phase != "done" || job.is_null() {
        let failure = flow.refusal.unwrap_or_else(|| "failed".to_owned());
        return change(context, |state| {
            end(state, Into::at("files", "failed", None).failed(&failure))
        });
    }
    let made = job["albums"].as_array().cloned().unwrap_or_default();
    let label = match made.as_slice() {
        [only] => only["title"].as_str().map(str::to_owned),
        _ => None,
    };
    let state = Into::at("files", "filling", label);
    change(context, |releases| releases.into = Some(state.clone()));
    let mut albums = Vec::new();
    for album in &made {
        let Some(id) = album["external"]["id"].as_str().map(str::to_owned) else {
            continue;
        };
        // Tel que l'extension le range, sans rien y remplacer : ce sont SES titres qui entrent.
        albums.push(extension_answer(context, ExtensionCall::Album { id }).await.ok());
    }
    let items = playlist_order(&job, &albums).into_iter().map(Item::External).collect();
    let ended = pour(context, target, items, state).await;
    change(context, |state| end(state, ended));
}

/// La playlist a sa fin à elle : l'envoi n'a plus rien à montrer.
fn end(state: &mut Releases, into: Into) {
    state.into = Some(into);
    state.target = None;
    state.flow = None;
}

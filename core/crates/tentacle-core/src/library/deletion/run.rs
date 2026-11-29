//! SUPPRIMER une sélection : par LOTS du contrat, l'un après l'autre, la
//! progression entre deux, un sort par titre. Portage à l'identique de
//! `packages/api-client/src/libraryDelete/useLibraryDeletion.ts` (`deleteBatch`,
//! la boucle, l'arrêt), de `deletionBatches` / `summarizeDeletion` (shared) et,
//! en direct, de ce que fait le serveur (`libraryDeletion.ts` : un titre à la
//! fois, jamais `DELETE /Items?ids=`, le sort d'après le statut).
//!
//! Jamais d'arrêt silencieux : un lot perdu (réseau, serveur) est retenté une
//! fois, puis ses titres comptent en échec, et la suite continue. « Arrêter »
//! ne coupe qu'entre deux lots : ce qui n'a pas été tenté est dit comme tel.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::rights::normalize_item_id;
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::library::LibraryEvent;
use crate::session::Provider;

/// La route du serveur (contrat gelé) et la taille de ses lots.
pub const DELETE_PATH: &str = "/api/library/deletion";
pub const BATCH_MAX: usize = 20;
const RETRY_AFTER_MS: u64 = 1_500;

/// Le sort d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryDeleteOutcome")]
pub enum Outcome {
    /// Jellyfin l'a supprimé, fichiers compris.
    Deleted,
    /// Déjà absent (une série supprimée avant son épisode, une autre fenêtre).
    Gone,
    /// Jellyfin refuse : ce compte ne peut pas supprimer CE titre.
    Forbidden,
    /// Jellyfin muet, en erreur, ou identifiant qu'il ne connaît pas.
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[ts(export, rename = "LibraryDeleteItemResult")]
pub struct ItemResult {
    pub id: String,
    pub outcome: Outcome,
}

#[derive(Serialize, Deserialize)]
struct BatchAnswer {
    results: Vec<ItemResult>,
}

/// Le bilan d'une suppression, lots réunis.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryDeletionSummary")]
pub struct Summary {
    /// Supprimés, ou déjà absents : dans les deux cas, plus dans la bibliothèque.
    pub removed: Vec<String>,
    /// Dont déjà absents avant l'appel.
    pub gone: Vec<String>,
    /// Refusés par Jellyfin : ce compte ne peut pas supprimer ces titres.
    pub forbidden: Vec<String>,
    /// Jellyfin muet ou en erreur — à retenter.
    pub failed: Vec<String>,
    /// Jamais tentés : la suppression a été arrêtée avant leur lot.
    pub skipped: Vec<String>,
}

/// Un titre sans réponse (lot perdu) est en échec.
pub fn summarize(requested: &[String], results: &[ItemResult]) -> Summary {
    let mut summary = Summary::default();
    // `new Map(results)` : la dernière réponse d'un titre l'emporte.
    let outcome_of: HashMap<&str, Outcome> = results
        .iter()
        .map(|result| (result.id.as_str(), result.outcome))
        .collect();
    for id in requested {
        let outcome = outcome_of.get(id.as_str()).copied().unwrap_or(Outcome::Failed);
        match outcome {
            Outcome::Deleted => summary.removed.push(id.clone()),
            Outcome::Gone => {
                summary.removed.push(id.clone());
                summary.gone.push(id.clone());
            }
            Outcome::Forbidden => summary.forbidden.push(id.clone()),
            Outcome::Failed => summary.failed.push(id.clone()),
        }
    }
    summary
}

/// Le sort d'un titre, d'après le statut de Jellyfin.
pub fn outcome_of_status(status: u16) -> Outcome {
    match status {
        200..=299 => Outcome::Deleted,
        401 | 403 => Outcome::Forbidden,
        404 => Outcome::Gone,
        _ => Outcome::Failed,
    }
}

/// Ce qu'on garde d'une suppression en cours : l'arrêt demandé.
#[derive(Default)]
pub struct RunState {
    pub running: bool,
    pub stop_requested: bool,
}

/// Un lot par le serveur : retenté une fois s'il se perd (un lot déjà passé
/// rend alors « déjà absent ») ; sinon, en échec.
async fn server_batch(context: &CoreContext, batch: &[String]) -> Vec<ItemResult> {
    for attempt in 0..2 {
        let answer = match context.tentacle() {
            Ok(server) => server
                .post::<BatchAnswer>(DELETE_PATH, &json!({ "ids": batch }))
                .await
                .ok(),
            Err(_) => None,
        };
        if let Some(answer) = answer {
            return answer.results;
        }
        if attempt == 0 {
            context.timers.wait(RETRY_AFTER_MS).await;
        }
    }
    failed(batch)
}

/// Un lot en direct : un titre à la fois, au nom du compte (Jellyfin juge chacun).
async fn direct_batch(context: &CoreContext, batch: &[String]) -> Vec<ItemResult> {
    let Ok(jellyfin) = context.jellyfin() else {
        return failed(batch);
    };
    let mut results = Vec::with_capacity(batch.len());
    for id in batch {
        // Un identifiant qui n'en est pas un ne part jamais dans une adresse.
        let Some(normalized) = normalize_item_id(id) else {
            results.push(ItemResult {
                id: id.clone(),
                outcome: Outcome::Failed,
            });
            continue;
        };
        let outcome = match jellyfin
            .execute(JellyfinRequest::delete(format!("/Items/{normalized}")))
            .await
        {
            Ok(()) => Outcome::Deleted,
            Err(JellyfinError::Transport(_)) => Outcome::Failed,
            Err(error) => error.status().map_or(Outcome::Failed, outcome_of_status),
        };
        results.push(ItemResult {
            id: id.clone(),
            outcome,
        });
    }
    results
}

fn failed(batch: &[String]) -> Vec<ItemResult> {
    batch
        .iter()
        .map(|id| ItemResult {
            id: id.clone(),
            outcome: Outcome::Failed,
        })
        .collect()
}

fn progress(context: &CoreContext, total: usize, processed: usize, removed: Vec<String>) {
    let stopping = context.read_state(|state: &RunState| state.stop_requested);
    context.events.emit(&Event::Library(LibraryEvent::DeletionProgress {
        total,
        processed,
        stopping,
        removed,
    }));
}

/// Rend la place à la fin d'une suppression — même abandonnée en route.
struct Running(CoreContext);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.with_state(|state: &mut RunState| {
            state.running = false;
            state.stop_requested = false;
        });
    }
}

/// Supprime ces titres, lot après lot, par le fournisseur de la fonction.
pub async fn run(context: &CoreContext, provider: Option<Provider>, ids: &[String]) -> Result<Summary, Refusal> {
    let by_server = match provider {
        Some(Provider::Tentacle) => true,
        Some(Provider::Jellyfin) => false,
        _ => return Err(Refusal("library_delete_unavailable")),
    };
    let busy = context.with_state(|state: &mut RunState| {
        let busy = state.running;
        if !busy {
            state.running = true;
            state.stop_requested = false;
        }
        busy
    });
    if busy {
        return Err(Refusal("library_delete_busy"));
    }
    let running = Running(context.clone());
    let mut attempted: Vec<String> = Vec::new();
    let mut results: Vec<ItemResult> = Vec::new();
    for batch in ids.chunks(BATCH_MAX) {
        if context.read_state(|state: &RunState| state.stop_requested) {
            break;
        }
        let batch_results = if by_server {
            server_batch(context, batch).await
        } else {
            direct_batch(context, batch).await
        };
        attempted.extend(batch.iter().cloned());
        let removed = batch_results
            .iter()
            .filter(|result| matches!(result.outcome, Outcome::Deleted | Outcome::Gone))
            .map(|result| result.id.clone())
            .collect();
        results.extend(batch_results);
        progress(context, ids.len(), attempted.len(), removed);
    }
    drop(running);
    let mut summary = summarize(&attempted, &results);
    let tried: HashSet<&str> = attempted.iter().map(String::as_str).collect();
    summary.skipped = ids.iter().filter(|id| !tried.contains(id.as_str())).cloned().collect();
    Ok(summary)
}

/// « Arrêter » : la suppression s'arrête avant son prochain lot.
pub fn stop(context: &CoreContext) -> bool {
    context.with_state(|state: &mut RunState| {
        if state.running {
            state.stop_requested = true;
        }
        state.running
    })
}

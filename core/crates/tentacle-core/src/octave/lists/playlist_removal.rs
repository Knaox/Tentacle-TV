//! RETIRER des titres d'une playlist, et l'ANNULER, d'un seul appel (`octave.playlistRemove`, `octave.playlistRestore`) — la
//! séquence que le bureau (`playlist_removal.rs`) et le mobile (`usePlaylistRemoval.ts`) tenaient chacun. La règle est dans
//! `selection/removal.rs` ; ici, ses requêtes et leur ordre :
//! - la playlist est lue TELLE QUE LE SERVEUR LA TIENT au moment du geste, avec les attentes de l'extension à leur place :
//!   chaque entrée retient ainsi la place où « Annuler » la remettra ;
//! - une attente se retire en annulant sa demande ; un refus sur une entrée arrête le retrait, ce qui est parti reste annulable ;
//! - remettre rejoue les entrées par place croissante, puis redemande les attentes.

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::offline_removal;
use crate::octave::extension::{gestures, music_extension};
use crate::octave::lists::page::facts;
use crate::octave::lists::pending_playlist::merge_playlist;
use crate::octave::net::{self, MusicCall};
use crate::octave::selection::{RemovalPending, RemovalPlan, RemovalRow, removal_plan, restore_order};

/// `Number.MAX_SAFE_INTEGER` : une attente qui n'avait pas dit sa place revient à la fin.
const END: i64 = 9_007_199_254_740_991;

/// Retire de la playlist les rangées `keys` (leur `rowKey` : une occurrence ; ou, `by_track`, la clé d'un titre : toutes ses
/// occurrences). Rend ce qui est VRAIMENT parti : c'est ce que `restore` remettra.
pub async fn remove(
    context: &CoreContext,
    playlist: &str,
    keys: &[String],
    by_track: bool,
) -> Result<RemovalPlan, Refusal> {
    // La page ouverte ne les montre plus dès maintenant ; ce qui n'aura pas pu partir y revient à la relecture.
    let list = format!("playlist:{playlist}");
    let before = facts::hold(context, &list);
    facts::show(context, &list, |held| held.without(keys, by_track));
    let told = take_out(context, playlist, keys, by_track).await;
    let nothing = !matches!(&told, Ok(gone) if !(gone.entries.is_empty() && gone.waits.is_empty()));
    facts::release(context, &list, before.filter(|_| nothing));
    told
}

async fn take_out(
    context: &CoreContext,
    playlist: &str,
    keys: &[String],
    by_track: bool,
) -> Result<RemovalPlan, Refusal> {
    let provider = music_extension(context).await;
    let waiting: Vec<Value> = match &provider {
        Some(provider) => gestures::pending(context, provider)
            .await
            .ok()
            .and_then(|told| told["items"].as_array().cloned())
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let id = playlist.to_owned();
    let detail = net::run(context, MusicCall::Playlist { id: id.clone() }).await?;
    let entries = detail["entries"].as_array().cloned().unwrap_or_default();
    let rows: Vec<RemovalRow> = merge_playlist(&entries, &waiting, playlist)
        .into_iter()
        .filter_map(|row| {
            let key = row["track"]["key"].as_str().map(str::to_owned);
            let mut row: RemovalRow = serde_json::from_value(row).ok()?;
            if by_track {
                row.row_key = key?;
            }
            Some(row)
        })
        .collect();
    let pending: Vec<RemovalPending> = waiting
        .into_iter()
        .filter_map(|item| serde_json::from_value(item).ok())
        .collect();
    let plan = removal_plan(&rows, keys, &pending);

    // Dès le premier titre parti, la copie gardée attend la fin de l'avis « Annuler » (`offline_removal`).
    offline_removal::hold(context, playlist);
    let mut gone = RemovalPlan::default();
    for wait in plan.waits {
        let cancelled = match &provider {
            Some(provider) => gestures::remove_pending(context, provider, &wait.operation_id).await,
            None => false,
        };
        if cancelled {
            gone.waits.push(wait);
        }
    }
    for entry in plan.entries {
        let call = MusicCall::RemoveEntry {
            id: id.clone(),
            entry_id: entry.entry_id.clone(),
        };
        if net::run(context, call).await.is_err() {
            break;
        }
        gone.entries.push(entry);
    }
    offline_removal::note_gone(context, playlist, left_the_list(&rows, &gone));
    offline_removal::settle(context, playlist);
    Ok(gone)
}

/// Les titres partis dont plus aucune occurrence n'est dans la playlist. PUR.
fn left_the_list(rows: &[RemovalRow], gone: &RemovalPlan) -> Vec<String> {
    let of = |track: &Value| track["key"].as_str().map(str::to_owned);
    let left: Vec<String> = tracks_of(gone).filter_map(of).collect();
    let listed = |key: &String| rows.iter().filter(|row| row.track["key"] == json!(key)).count();
    let departed = |key: &String| left.iter().filter(|one| *one == key).count();
    let mut out: Vec<String> = Vec::new();
    for key in &left {
        if departed(key) >= listed(key) && !out.contains(key) {
            out.push(key.clone());
        }
    }
    out
}

fn tracks_of(gone: &RemovalPlan) -> impl Iterator<Item = &Value> {
    let entries = gone.entries.iter().map(|entry| &entry.track);
    entries.chain(gone.waits.iter().map(|wait| &wait.track))
}

/// « Annuler » : chaque titre revient à sa place. `false` : tout n'est pas revenu.
pub async fn restore(context: &CoreContext, playlist: &str, gone: &RemovalPlan) -> bool {
    let mut whole = true;
    // Rien ne se relit pendant que les titres reviennent un à un.
    offline_removal::hold(context, playlist);
    for entry in restore_order(&gone.entries) {
        let call = MusicCall::InsertEntries {
            id: playlist.to_owned(),
            item_ids: entry.item_id.into_iter().collect(),
            position: Some(entry.position as f64),
            // Remis à SA place : la tête imposée, jamais le réglage « nouveaux titres en bas » de la playlist.
            place: (entry.position == 0).then(|| "top".to_owned()),
        };
        if net::run(context, call).await.is_err() {
            whole = false;
            break;
        }
    }
    let waits = gone
        .waits
        .iter()
        .filter_map(|wait| Some((wait.external_id.as_deref()?, wait)));
    let provider = if gone.waits.is_empty() {
        None
    } else {
        music_extension(context).await
    };
    for (external_id, wait) in waits {
        whole &= match &provider {
            Some(provider) => {
                let position = json!(wait.position.unwrap_or(END));
                let body = gestures::playlist_add_body(external_id, playlist, &position, wait.duplicate);
                gestures::action(context, provider, "playlistAdd", body).await["ok"] == true
            }
            None => false,
        };
    }
    if whole {
        let back: Vec<String> = tracks_of(gone)
            .filter_map(|track| track["key"].as_str().map(str::to_owned))
            .collect();
        offline_removal::note_back(context, playlist, &back);
    }
    offline_removal::settle(context, playlist);
    whole
}

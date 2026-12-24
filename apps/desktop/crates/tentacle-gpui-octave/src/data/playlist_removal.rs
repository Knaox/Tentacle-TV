//! RETIRER d'une playlist d'un geste, et l'ANNULER — `usePlaylistRemoval.ts` : la sélection (« Retirer d'ici »), le
//! menu d'un titre. La règle est au moteur (`selection` › `removal`, `restoreOrder` — `removalPlan.ts`) : chaque
//! entrée retient sa place parmi les entrées Jellyfin, lue sur la playlist telle que le serveur la tient au moment du
//! geste. UN avis — « « Titre » retiré de « X » », « 3 titres retirés de « X » » — avec « Annuler », qui remet chaque
//! titre à sa place. Un refus arrête le retrait ; ce qui est parti reste annulable. Une rangée EN ATTENTE de l'extension
//! de musique se retire aussi : son opération est annulée (`removePending`), et « Annuler » rejoue l'ajout.

use gpui::App;
use serde_json::{Value, json};
use tentacle_client::{Client, MusicCall};
use tentacle_gpui_kit::{components, engine, t};

use super::{door, music};

fn refresh(playlist: &str, cx: &mut App) {
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &playlist.to_owned()));
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
    super::offline_sync::playlist_changed(playlist, cx);
    super::playlist_add::notify_changed(cx);
}

/// Les rangées de la playlist (`ListRow`, chacune par la clé de son titre), telles que le serveur les tient — avec les
/// attentes de l'extension à leur place (`mergePlaylist`) — et ces attentes (`PendingMusicItem`).
async fn rows(client: &Client, playlist: &str) -> Result<(Vec<Value>, Vec<Value>), String> {
    let detail = music::playlist(client.clone(), playlist.to_owned()).await?;
    let pending = door::ask(client, json!({ "type": "extension", "call": "pending" }))
        .await
        .unwrap_or_default();
    let ours = |item: &&Value| item["kind"] == "playlistAdd" && item["playlistId"].as_str() == Some(playlist);
    let items: Vec<Value> = pending["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(ours)
        .cloned()
        .collect();
    let merged = super::playlist_pending::with_pending(client, playlist, detail).await;
    let rows = merged
        .entries
        .iter()
        .map(|entry| {
            let (pending, id) = match entry.entry_id.strip_prefix("pending:") {
                Some(operation) => (json!({ "operationId": operation }), Value::Null),
                None => (Value::Null, json!(entry.entry_id)),
            };
            json!({ "rowKey": entry.track.key, "track": entry.track.raw, "entryId": id, "pending": pending })
        })
        .collect();
    Ok((rows, items))
}

/// Les attentes retirées : leurs opérations annulées ; rend celles qui l'ont été.
async fn cancel_waits(client: &Client, waits: &[Value]) -> Vec<Value> {
    let mut cancelled = Vec::new();
    for wait in waits {
        let call = json!({ "type": "extension", "call": "removePending", "operationId": wait["operationId"] });
        if door::ask(client, call).await.is_ok_and(|told| told == true) {
            cancelled.push(wait.clone());
        }
    }
    cancelled
}

/// Retire de `playlist` les rangées des titres `keys` (toutes leurs occurrences, comme la règle).
pub fn remove_tracks(playlist: String, name: String, keys: Vec<String>, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let plan = match rows(&client, &playlist).await {
            Ok((rows, pending)) => door::ask(
                &client,
                json!({ "type": "selection", "op": "removal", "rows": rows, "keys": keys, "pending": pending }),
            )
            .await
            .ok()
            .map(|told| told["removal"].clone()),
            Err(_) => None,
        };
        let plan = plan.unwrap_or_default();
        let waits = cancel_waits(&client, plan["waits"].as_array().map(Vec::as_slice).unwrap_or_default()).await;
        let mut removed: Vec<Value> = Vec::new();
        for entry in plan["entries"].as_array().into_iter().flatten() {
            let call = MusicCall::RemoveEntry {
                id: playlist.clone(),
                entry_id: entry["entryId"].as_str().unwrap_or_default().to_owned(),
            };
            if music::music(&client, call).await.is_err() {
                break;
            }
            removed.push(entry.clone());
        }
        cx.update(|cx| {
            refresh(&playlist, cx);
            let gone: Vec<&Value> = removed.iter().chain(&waits).collect();
            if gone.is_empty() {
                components::toast::failed(cx, t!("music:refusal.failed"));
                return;
            }
            let said = match gone.as_slice() {
                [one] => t!(
                    "music:playlist.removedOne",
                    title = one["track"]["title"].as_str().unwrap_or_default().to_owned(),
                    name = name.clone()
                ),
                many => t!("music:playlist.removedMany", count = many.len(), name = name.clone()),
            };
            components::toast::show_with_action(cx, said, t!("music:playlist.undo"), move |cx| {
                restore(playlist.clone(), name.clone(), removed.clone(), waits.clone(), cx)
            });
        });
    })
    .detach();
}

/// « Annuler » : chaque entrée retirée revient à sa place (`applyRestore`), dans l'ordre de `restoreOrder` ; chaque
/// attente annulée est redemandée à l'extension (son titre, sa position voulue, son doublon).
fn restore(playlist: String, name: String, removed: Vec<Value>, waits: Vec<Value>, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let order = door::ask(
            &client,
            json!({ "type": "selection", "op": "restoreOrder", "entries": removed }),
        )
        .await
        .map(|told| told["restore"].clone());
        let mut restored = order.is_ok();
        for entry in order.as_ref().ok().and_then(Value::as_array).into_iter().flatten() {
            let call = MusicCall::InsertEntries {
                id: playlist.clone(),
                item_ids: vec![entry["itemId"].as_str().unwrap_or_default().to_owned()],
                position: entry["position"].as_f64(),
                // Remis à SA place : la tête imposée, jamais le réglage « nouveaux titres en bas » (vague 4L).
                place: (entry["position"].as_f64() == Some(0.0)).then(|| "top".to_owned()),
            };
            if music::music(&client, call).await.is_err() {
                restored = false;
                break;
            }
        }
        for wait in &waits {
            let call = json!({ "type": "extension", "call": "playlistAdd", "externalId": wait["externalId"],
                "playlistId": playlist, "position": wait["position"].as_i64().unwrap_or(i64::from(i32::MAX)),
                "duplicate": wait["duplicate"] });
            restored &= door::ask(&client, call).await.is_ok_and(|told| told["ok"] == true);
        }
        cx.update(|cx| {
            refresh(&playlist, cx);
            let said = if restored {
                t!("music:playlist.restored", name = name)
            } else {
                t!("music:refusal.failed")
            };
            components::toast::show(cx, said);
        });
    })
    .detach();
}

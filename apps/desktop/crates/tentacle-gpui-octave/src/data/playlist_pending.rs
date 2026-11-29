//! Les attentes de l'extension de musique dans une PLAYLIST — `PlaylistView` › `mergePlaylist`
//! (le moteur) : chaque ajout que l'extension tient encore (un titre hors bibliothèque ajouté, ou confié par un
//! import) paraît à sa place, « en attente », jusqu'à ce que l'entrée Jellyfin le remplace. Sans extension, ou sans
//! attente pour cette playlist : la playlist telle quelle.

use serde_json::{Value, json};
use tentacle_client::Client;

use super::door;
use super::models::{PlaylistDetail, Track};
use super::playlist_models::PlaylistEntry;

/// Une rangée en attente porte l'identifiant `pending:<operation>` : ni réordonnée, ni retirée comme une entrée Jellyfin.
pub fn is_pending(entry_id: &str) -> bool {
    entry_id.starts_with("pending:")
}

pub async fn with_pending(client: &Client, id: &str, detail: PlaylistDetail) -> PlaylistDetail {
    let told = door::ask(client, json!({ "type": "extension", "call": "pending" }))
        .await
        .unwrap_or_default();
    let ours = |item: &&Value| item["kind"] == "playlistAdd" && item["playlistId"].as_str() == Some(id);
    let items: Vec<Value> = told["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(ours)
        .cloned()
        .collect();
    if items.is_empty() {
        return detail;
    }
    let entries: Vec<Value> = detail.entries.iter().map(|entry| entry.raw.clone()).collect();
    let ask = json!({ "type": "page", "op": "mergePlaylist", "entries": entries, "pending": items, "playlistId": id });
    let Ok(told) = door::ask(client, ask).await else {
        return detail;
    };
    let Some(rows) = told["likedRows"].as_array() else {
        return detail;
    };
    let stats_of = |entry_id: &str| {
        let found = detail.entries.iter().find(|entry| entry.entry_id == entry_id);
        found.map_or(Value::Null, |entry| entry.stats.clone())
    };
    let merged = rows
        .iter()
        .filter_map(|row| {
            let entry_id = row["entryId"].as_str().or(row["rowKey"].as_str())?.to_owned();
            Some(PlaylistEntry {
                stats: stats_of(&entry_id),
                track: Track::from_value(&row["track"])?,
                raw: row.clone(),
                entry_id,
            })
        })
        .collect();
    PlaylistDetail {
        entries: merged,
        ..detail
    }
}

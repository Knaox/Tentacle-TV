//! Les DOUBLONS d'un ajout à une playlist, par la règle du moteur (`octave.selection` › `bulkAdd` puis `pickAdd` —
//! `bulkRules.ts`, `playlistHasTrack`) : un titre est déjà dans la playlist s'il y est par la règle « même morceau »
//! (même clé, même élément Jellyfin, même enregistrement, ou titre de base, artiste commun et durée à ± 2 s) — plus
//! seulement par son élément Jellyfin. Les ajouts encore en attente de l'extension n'y entrent pas : le bureau ne
//! les tient pas. Un titre sans élément Jellyfin (hors bibliothèque) est laissé de côté, comme avant.

use std::collections::HashMap;

use serde_json::{Value, json};
use tentacle_client::{Client, MusicCall};

use super::door;
use super::models::Track;
use super::music;

/// Ce qu'un ajout ferait entrer (identifiants Jellyfin, dans l'ordre de `tracksToAdd`).
pub struct AddPlan {
    /// Tout, doublons compris : les nouveaux, puis les doublons.
    pub all: Vec<String>,
    /// Sans les doublons.
    pub fresh: Vec<String>,
}

impl AddPlan {
    pub fn duplicates(&self) -> usize {
        self.all.len() - self.fresh.len()
    }
}

fn keys(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pick| pick["key"].as_str().or(pick.as_str()).map(str::to_owned))
        .collect()
}

async fn pick(client: &Client, plan: &Value, choice: &str) -> Option<Vec<String>> {
    let told = door::ask(
        client,
        json!({ "type": "selection", "op": "pickAdd", "plan": plan, "choice": choice }),
    )
    .await
    .ok()?;
    Some(keys(&told["toAdd"]))
}

/// Les titres de cet ajout face à la playlist `playlist_id` ; une playlist illisible n'a aucun doublon.
pub async fn plan(client: &Client, playlist_id: &str, tracks: &[Track]) -> AddPlan {
    let ids: HashMap<&str, &str> = tracks
        .iter()
        .filter_map(|track| Some((track.key.as_str(), track.jellyfin_id.as_deref()?)))
        .collect();
    let skip: Vec<&str> = tracks
        .iter()
        .filter(|track| track.jellyfin_id.is_none())
        .map(|track| track.key.as_str())
        .collect();
    let entries = music::music(
        client,
        MusicCall::Playlist {
            id: playlist_id.to_owned(),
        },
    )
    .await
    .map(|detail| detail["entries"].clone())
    .unwrap_or_else(|_| json!([]));
    let raws: Vec<&Value> = tracks.iter().map(|track| &track.raw).collect();
    let ask = json!({ "type": "selection", "op": "bulkAdd", "tracks": raws, "entries": &entries,
        "playlistId": playlist_id, "skip": skip });
    let to_ids = |keys: Vec<String>| -> Vec<String> {
        keys.iter()
            .filter_map(|key| ids.get(key.as_str()).map(|id| (*id).to_owned()))
            .collect()
    };
    let told = door::ask(client, ask).await.ok();
    if let Some(plan) = told.map(|told| told["bulkAdd"].clone()).filter(Value::is_object)
        && let (Some(all), Some(fresh)) = (pick(client, &plan, "all").await, pick(client, &plan, "skip").await)
    {
        return AddPlan {
            all: to_ids(all),
            fresh: to_ids(fresh),
        };
    }
    // Le moteur muet : la vérification d'avant, par l'élément Jellyfin seul (les nouveaux, puis les doublons).
    let present: Vec<&str> = entries
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["track"]["jellyfinId"].as_str())
        .collect();
    let ids = tracks.iter().filter_map(|track| track.jellyfin_id.clone());
    let (fresh, duplicates): (Vec<String>, Vec<String>) = ids.partition(|id| !present.contains(&id.as_str()));
    AddPlan {
        all: fresh.iter().chain(&duplicates).cloned().collect(),
        fresh,
    }
}

/// Un titre de l'EXTENSION (hors bibliothèque) est-il déjà dans cette playlist — une entrée, ou un ajout encore en
/// attente (`playlistHasTrack`, règle du moteur) ? Vague 4M, M-19 : le bureau l'ajoutait sans demander ; déjà là,
/// rien ne changeait à l'écran (Jellyfin ne garde jamais deux fois le même élément, l'attente se fondait dans
/// l'entrée) et l'ajout semblait avoir disparu. Moteur ou playlist muets : non (l'ajout part, comme avant).
pub async fn external_duplicate(client: &Client, playlist_id: &str, track: &Track) -> bool {
    let pending = super::playlist_pending::read_pending(client).await;
    let entries = music::music(
        client,
        MusicCall::Playlist {
            id: playlist_id.to_owned(),
        },
    )
    .await
    .map(|detail| detail["entries"].clone())
    .unwrap_or_else(|_| json!([]));
    let ask = json!({ "type": "selection", "op": "bulkAdd", "tracks": [&track.raw], "entries": entries,
        "pending": pending["items"], "playlistId": playlist_id });
    door::ask(client, ask)
        .await
        .ok()
        .and_then(|told| told["bulkAdd"]["duplicates"].as_array().map(|keys| !keys.is_empty()))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tentacle_client::OctaveIntent;

    /// Un titre COMPLET, tel que le serveur l'envoie : l'intention se lit (sinon le repli masquerait la règle).
    #[test]
    fn un_titre_du_serveur_forme_une_intention_d_ajout_groupe() {
        let track = json!({
            "key": "jf:a1", "jellyfinId": "a1", "external": null, "title": "Song (feat. X)",
            "artists": [{ "name": "Artiste", "mbid": null, "jellyfinId": "ar1" }],
            "album": { "title": "Album", "mbid": null, "jellyfinId": "al1" },
            "durationMs": 200000, "trackNumber": 3, "discNumber": 1, "year": 2020, "artworkUrl": "/api/music/art/a1",
            "mbids": { "recording": null, "release": null, "releaseGroup": null, "artists": [] },
            "availability": "library", "format": { "codec": "flac", "bitDepth": 16, "sampleRate": 44100 },
            "favorite": false, "explicit": false,
        });
        let intent = json!({ "domain": "octave", "type": "selection", "op": "bulkAdd", "tracks": [track],
            "entries": [{ "entryId": "e1", "position": 0, "track": track }], "playlistId": "pl", "skip": [] });
        assert!(serde_json::from_value::<OctaveIntent>(intent).is_ok());
    }
}

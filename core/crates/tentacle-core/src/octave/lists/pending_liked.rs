//! Les titres EN ATTENTE mêlés à « Titres likés » — `shared/octave/pendingMerge.ts` › `mergeLiked` : ce qu'on vient
//! d'aimer chez l'extension de musique paraît tout de suite, en tête (le plus récent d'abord), cœur plein, « en
//! attente », jusqu'à ce que l'élément Jellyfin le remplace. Jamais deux fois : une attente dont le jumeau est déjà un
//! favori (même enregistrement, même clé, ou jumeaux par la règle des titres), ou déjà une autre attente, s'efface.
//! Un ajout de playlist n'y entre pas ; un échec reste visible comme tel.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::{Value, json};

use crate::octave::twins::{TwinTrack, same_recording_of};

fn twin(track: &Value) -> TwinTrack {
    serde_json::from_value(track.clone()).unwrap_or_default()
}

fn recording(track: &Value) -> Option<&str> {
    track
        .pointer("/mbids/recording")
        .and_then(Value::as_str)
        .filter(|mbid| !mbid.is_empty())
}

fn created(item: &Value) -> f64 {
    item["createdAt"].as_f64().unwrap_or(0.0)
}

/// `pendingRow` : la rangée d'une attente (`pending:<operationId>`), son titre « en attente » (une entrée IMPORTÉE
/// garde la disponibilité que l'extension lui donne), cœur plein pour un « j'aime ».
pub(super) fn pending_row(item: &Value) -> Value {
    let mut track = item["track"].clone();
    if item["imported"] != true {
        track["availability"] = json!("pending");
    }
    if item["kind"] == "like" {
        track["favorite"] = json!(true);
    }
    let note = item["note"].as_str().filter(|note| !note.is_empty());
    let operation = item["operationId"].as_str().unwrap_or_default();
    json!({ "rowKey": format!("pending:{operation}"), "track": track,
        "pending": { "operationId": operation, "failed": item["state"] == "failed", "note": note }, "entryId": null })
}

/// `mergeLiked` : les attentes d'abord (les plus récentes en tête), puis les favoris Jellyfin.
pub fn merge_liked(liked: &[Value], pending: &[Value]) -> Vec<Value> {
    let favorites: Vec<TwinTrack> = liked.iter().map(twin).collect();
    let recordings: HashSet<&str> = liked.iter().filter_map(recording).collect();
    let keys: HashSet<&str> = liked.iter().filter_map(|track| track["key"].as_str()).collect();
    let mut likes: Vec<&Value> = pending.iter().filter(|item| item["kind"] == "like").collect();
    // Comme `sort((a, b) => a.createdAt - b.createdAt)` : stable, une égalité garde l'ordre d'arrivée.
    likes.sort_by(|a, b| created(a).partial_cmp(&created(b)).unwrap_or(Ordering::Equal));
    let mut kept: Vec<(&Value, TwinTrack)> = Vec::new();
    for item in likes {
        let track = &item["track"];
        let there = recording(track).is_some_and(|mbid| recordings.contains(mbid))
            || track["key"].as_str().is_some_and(|key| keys.contains(key));
        let own = twin(track);
        if there
            || favorites.iter().any(|favorite| same_recording_of(favorite, &own))
            || kept.iter().any(|(_, other)| same_recording_of(other, &own))
        {
            continue;
        }
        kept.push((item, own));
    }
    kept.sort_by(|a, b| created(b.0).partial_cmp(&created(a.0)).unwrap_or(Ordering::Equal));
    let liked_rows = liked
        .iter()
        .map(|track| json!({ "rowKey": track["key"], "track": track, "pending": null, "entryId": null }));
    kept.iter()
        .map(|(item, _)| pending_row(item))
        .chain(liked_rows)
        .collect()
}

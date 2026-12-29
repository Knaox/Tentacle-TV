//! DES TITRES QUI ENTRENT dans une playlist : leur image dans la page ouverte, puis leur envoi, dans l'ordre.

use serde_json::{Value, json};

use super::add::PlaylistAddTold;
use super::{acquire, library_id, outside_id, reason_of};
use crate::context::CoreContext;
use crate::octave::extension::{MusicProvider, gestures};
use crate::octave::lists::page::facts;
use crate::octave::net::{self, MusicCall};
use crate::octave::rows;
use crate::octave::track::TrackRef;

/// `Number.MAX_SAFE_INTEGER` : à la fin, quand on ne sait pas combien elle en a.
const END: i64 = 9_007_199_254_740_991;

/// Un titre qui entre, et s'il était déjà là (confirmé).
pub struct Entering {
    pub track: TrackRef,
    pub duplicate: bool,
}

/// La playlist ouverte les montre à leur place, avant le serveur.
pub fn show(context: &CoreContext, id: &str, entering: &[Entering], at: Option<i64>) {
    let now = context.now_ms();
    let shown: Vec<Value> = entering
        .iter()
        .map(|one| rows::dressed_track(context, &one.track))
        .collect();
    facts::show(context, &format!("playlist:{id}"), |held| {
        let mut entries = held.source["entries"].as_array().cloned().unwrap_or_default();
        let start = at.unwrap_or(END).clamp(0, entries.len() as i64) as usize;
        let mut inside = start;
        for (index, (one, mut track)) in entering.iter().zip(shown).enumerate() {
            if library_id(&one.track).is_some() {
                let entry = json!({ "entryId": format!("new:{now}:{index}"), "position": 0, "track": track,
                    "stats": { "addedAt": now, "plays": 0, "lastPlayedAt": null } });
                entries.insert(inside, entry);
                inside += 1;
            } else {
                track["availability"] = json!("pending");
                held.pending.push(json!({
                    "operationId": format!("new:{now}:{index}"), "externalId": track["external"]["id"], "kind": "playlistAdd",
                    "playlistId": id, "position": start + index, "track": track, "state": "pending", "createdAt": now,
                    "duplicate": one.duplicate,
                }));
            }
        }
        for (position, entry) in entries.iter_mut().enumerate() {
            entry["position"] = json!(position);
        }
        held.source["trackCount"] = json!(entries.len());
        held.source["entries"] = Value::Array(entries);
    });
}

/// Les fait entrer à `at` ; rend ce qui est entré jusqu'au premier refus (`insert`).
pub async fn insert(
    context: &CoreContext,
    provider: Option<&MusicProvider>,
    id: &str,
    entering: &[Entering],
    at: Option<i64>,
) -> PlaylistAddTold {
    let mut told = PlaylistAddTold::default();
    let ids: Vec<String> = entering
        .iter()
        .filter_map(|one| library_id(&one.track).map(str::to_owned))
        .collect();
    let mut next = at.unwrap_or(END);
    if !ids.is_empty() {
        let count = ids.len();
        let call = MusicCall::InsertEntries {
            id: id.to_owned(),
            item_ids: ids,
            position: at.map(|at| at as f64),
            place: None,
        };
        if net::run(context, call).await.is_err() {
            told.refusal = Some(acquire::refusal(context, provider, "failed").await);
            return told;
        }
        told.added = count;
        next = next.saturating_add(count as i64).min(END);
    }
    for one in entering {
        let Some((provider, external)) =
            provider.and_then(|provider| Some((provider, outside_id(provider, &one.track)?)))
        else {
            continue;
        };
        if library_id(&one.track).is_some() {
            continue;
        }
        let reason = if acquire::exhausted(&acquire::rights(context, provider).await) {
            Some("quota".to_owned())
        } else {
            let body = gestures::playlist_add_body(external, id, &json!(next), one.duplicate);
            let outcome = gestures::action(context, provider, "playlistAdd", body).await;
            if outcome["ok"] == true {
                if outcome["state"] == "pending" {
                    told.waiting += 1;
                    told.left = acquire::took_one(context, provider).await;
                }
                None
            } else {
                Some(reason_of(&outcome).to_owned())
            }
        };
        if let Some(reason) = reason {
            told.refusal = Some(acquire::refusal(context, Some(provider), &reason).await);
            return told;
        }
        told.added += 1;
        next = next.saturating_add(1).min(END);
    }
    told
}

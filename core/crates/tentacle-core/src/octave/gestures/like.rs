//! LE CŒUR d'un titre — `useTrackActions.ts` › `toggleLike`. Il se voit au toucher, partout : les listes ouvertes, la file,
//! le lecteur (`octave.heartChanged`, `octave.favoritesChanged`) ; un refus le défait.
//!
//! De la bibliothèque : le favori de Jellyfin. D'ailleurs : l'extension l'ajoute à la bibliothèque, et il paraît « en
//! attente » dans « Titres likés ».

use serde_json::{Map, Value, json};

use super::{GestureTold, acquire, library_id, outside_id, reason_of};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::{FavoriteChange, OctaveEvent};
use crate::octave::extension::{gestures, music_extension};
use crate::octave::lists::page::facts;
use crate::octave::net::{self, MusicCall};
use crate::octave::player::actions::queue_gesture;
use crate::octave::player::shell::act;
use crate::octave::queue::QueueGesture;
use crate::octave::rows::{self, waiting::LIKED};
use crate::octave::track::TrackRef;

/// Le cœur se voit : ici, dans la file, et chez tous ceux qui montrent ce titre.
fn show(context: &CoreContext, track: &TrackRef, liked: bool) {
    let key = track.key().to_owned();
    let gesture = QueueGesture::PatchTracks {
        key: key.clone(),
        patch: Map::from_iter([("favorite".to_owned(), Value::from(liked))]),
    };
    act(context, |octave, fx, now_ms, draw| {
        queue_gesture(octave, fx, &gesture, draw, now_ms)
    });
    if let Some(id) = library_id(track) {
        let changes = vec![FavoriteChange {
            jellyfin_id: id.to_owned(),
            favorite: liked,
        }];
        context
            .events
            .emit(&Event::Octave(OctaveEvent::FavoritesChanged { changes }));
    }
    context
        .events
        .emit(&Event::Octave(OctaveEvent::HeartChanged { key, on: liked }));
}

/// « Titres likés », si elle est ouverte : il y entre en tête, ou en sort.
fn show_in_liked(context: &CoreContext, track: &TrackRef, liked: bool) {
    let (key, now) = (track.key().to_owned(), context.now_ms());
    let mut shown = rows::dressed_track(context, track);
    shown["favorite"] = json!(true);
    let library = library_id(track).map(str::to_owned);
    facts::show(context, LIKED, |held| {
        let count = |items: &Value| items.as_array().map_or(0, Vec::len);
        let before = count(&held.source["items"]);
        if let Some(items) = held.source["items"].as_array_mut() {
            items.retain(|item| item["key"] != key.as_str());
        }
        held.pending
            .retain(|item| !(item["kind"] == "like" && item["track"]["key"] == key.as_str()));
        match &library {
            Some(id) if liked => {
                if let Some(items) = held.source["items"].as_array_mut() {
                    items.insert(0, shown);
                }
                if held.source["stats"].is_object() {
                    held.source["stats"][id] = json!({ "addedAt": now, "plays": 0, "lastPlayedAt": null });
                }
            }
            None if liked => held.pending.push(json!({
                "operationId": format!("new:{key}"), "kind": "like", "playlistId": null, "position": null,
                "externalId": shown["external"]["id"], "track": shown, "state": "pending", "createdAt": now,
            })),
            _ => {}
        }
        let after = count(&held.source["items"]);
        if let Some(total) = held.source["total"].as_i64() {
            held.source["total"] = json!((total + after as i64 - before as i64).max(0));
        }
    });
}

async fn send(context: &CoreContext, track: &TrackRef, liked: bool) -> GestureTold {
    if let Some(id) = library_id(track) {
        let call = MusicCall::SetFavorite {
            id: id.to_owned(),
            favorite: liked,
        };
        if net::run(context, call).await.is_ok() {
            return GestureTold {
                done: true,
                ..GestureTold::default()
            };
        }
        return refused(context, "failed").await;
    }
    let Some(provider) = music_extension(context).await else {
        return refused(context, "unavailable").await;
    };
    let Some(id) = outside_id(&provider, track) else {
        return refused(context, "unavailable").await;
    };
    if liked && acquire::exhausted(&acquire::rights(context, &provider).await) {
        return refused(context, "quota").await;
    }
    let body = json!({ "externalId": id, "liked": liked });
    let outcome = gestures::action(context, &provider, "like", body).await;
    if outcome["ok"] != true {
        return refused(context, reason_of(&outcome)).await;
    }
    let pending = liked && outcome["state"] == "pending";
    GestureTold {
        done: true,
        pending,
        left: if pending {
            acquire::took_one(context, &provider).await
        } else {
            None
        },
        refusal: None,
    }
}

async fn refused(context: &CoreContext, reason: &str) -> GestureTold {
    let provider = music_extension(context).await;
    GestureTold {
        refusal: Some(acquire::refusal(context, provider.as_ref(), reason).await),
        ..GestureTold::default()
    }
}

pub async fn track_like(context: &CoreContext, track: &TrackRef, liked: bool) -> GestureTold {
    // L'image d'avant se prend avant le cœur : un refus la rend telle quelle.
    let before = facts::hold(context, LIKED);
    show(context, track, liked);
    show_in_liked(context, track, liked);
    let told = send(context, track, liked).await;
    facts::release(context, LIKED, before.filter(|_| !told.done));
    if !told.done {
        show(context, track, !liked);
    }
    told
}

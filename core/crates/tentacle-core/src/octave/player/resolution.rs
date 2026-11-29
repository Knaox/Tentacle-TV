//! Un titre hors bibliothèque vient d'avoir son élément Jellyfin
//! (`music:resolved`) — `octaveResolution.ts`. Sans geste de l'utilisateur :
//! toutes ses entrées de la file deviennent le titre de la bibliothèque, à la
//! même place ; le titre COURANT et le SUIVANT préchargé basculent leur source
//! à chaud (`swapSource`), sous la clé que le moteur connaît déjà.

use serde_json::{Value, json};

use super::{Effect, EngineCommand};
use crate::octave::js;
use crate::octave::queue::{QueueItem, current_item, replace_track};
use crate::octave::state::OctaveState;
use crate::octave::track::{Track, TrackRef};

pub fn matches_external(track: &Track, plugin_id: &str, external_id: &str) -> bool {
    track.field("external").is_some_and(|external| {
        external["pluginId"].as_str() == Some(plugin_id) && external["id"].as_str() == Some(external_id)
    })
}

/// Le titre de la bibliothèque qui remplace l'externe : celui de l'évènement
/// (le cœur gardé s'il l'était), sinon l'externe requalifié.
pub fn resolved_track_of(old: &Track, event: &Value) -> Track {
    if let Some(track) = event["track"].as_object().filter(|track| !track.is_empty()) {
        let mut next = Track(track.clone());
        if !js::truthy(next.field("favorite")) {
            match old.field("favorite") {
                Some(favorite) => next.0.insert("favorite".to_owned(), favorite.clone()),
                None => next.0.remove("favorite"),
            };
        }
        return next;
    }
    let jellyfin_id = event["jellyfinId"].as_str().unwrap_or_default();
    let mut mbids = old
        .field("mbids")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let known = mbids.get("recording").cloned().unwrap_or(Value::Null);
    let recording = Some(&event["recording"])
        .filter(|recording| !recording.is_null())
        .cloned();
    mbids.insert("recording".to_owned(), recording.unwrap_or(known));
    old.with([
        ("key".to_owned(), json!(format!("jf:{jellyfin_id}"))),
        ("jellyfinId".to_owned(), json!(jellyfin_id)),
        ("availability".to_owned(), json!("library")),
        ("mbids".to_owned(), Value::Object(mbids)),
    ])
}

/// La file prend le titre résolu ; si le moteur tient une de ses entrées, sa
/// source est redemandée pour la lui donner à chaud.
pub fn apply_resolution(octave: &mut OctaveState, fx: &mut Vec<Effect>, event: &Value) {
    let (Some(plugin_id), Some(external_id)) = (event["pluginId"].as_str(), event["externalId"].as_str()) else {
        return;
    };
    let matches = |track: &Track| matches_external(track, plugin_id, external_id);
    let affected: Vec<QueueItem> = octave
        .queue
        .items
        .iter()
        .filter(|item| matches(&item.track))
        .cloned()
        .collect();
    let Some(first) = affected.first() else {
        return;
    };
    let resolved = TrackRef::new(resolved_track_of(&first.track, event));
    let Some(queue) = replace_track(&octave.queue, matches, &resolved) else {
        return;
    };
    octave.set_queue(queue);
    let now_uid = current_item(&octave.queue).map(|item| item.uid.clone());
    let held = |uid: &String| Some(uid) == now_uid.as_ref();
    if affected.iter().any(|item| held(&item.uid)) {
        octave.player.snapshot.current = Some(resolved.clone());
        octave.player.touch();
    }
    // Les entrées que le moteur tient déjà (courant, suivant) basculent leur source.
    let player = &octave.player;
    let live: Vec<String> = affected
        .iter()
        .map(|item| &item.uid)
        .filter(|uid| player.engine_keys.contains_key(*uid) && (held(uid) || Some(*uid) == player.next_uid.as_ref()))
        .cloned()
        .collect();
    if !live.is_empty() {
        fx.push(Effect::SwapResolved {
            resolved,
            live,
            now_uid,
        });
    }
}

/// La source du titre résolu est là : le moteur la reçoit sous les clés qu'il connaît.
pub fn swap_resolved(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    resolved: &Track,
    live: &[String],
    now_uid: Option<&String>,
    source: &Value,
) {
    let player = &mut octave.player;
    for uid in live {
        if let Some(engine_key) = player.engine_keys.get(uid) {
            let mut swapped = source.clone();
            swapped["trackKey"] = json!(engine_key);
            fx.push(Effect::Engine(EngineCommand::SwapSource {
                track_key: engine_key.clone(),
                source: swapped,
            }));
        }
    }
    let from_device = source.get("kept").is_some_and(|kept| !kept.is_null());
    if live.iter().any(|uid| Some(uid) == player.next_uid.as_ref()) {
        player.next_from_device = from_device;
    }
    if live.iter().any(|uid| Some(uid) == now_uid) {
        let format = Some(&source["format"])
            .filter(|format| !format.is_null())
            .or_else(|| resolved.field("format"));
        let snapshot = &mut player.snapshot;
        snapshot.origin = source["origin"].as_str().map(str::to_owned);
        snapshot.from_device = from_device;
        snapshot.format = format.cloned();
        player.touch();
    }
}

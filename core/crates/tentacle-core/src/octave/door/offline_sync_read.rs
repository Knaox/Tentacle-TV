//! Ce que la tenue à jour demande au serveur — `syncInputs.ts` : le contenu d'aujourd'hui des playlists
//! gardées (« Titres likés » comprise), une playlist de la bibliothèque lue COMME ELLE SE MONTRE (ses
//! entrées Jellyfin ET les titres que l'extension tient encore pour elle, `mergePlaylist`), les attentes
//! de l'extension (une fois par passage), et la forme voulue pour les titres de la bibliothèque gardés.
//! Une lecture qui échoue ne donne RIEN : la règle laisse alors ce qui est gardé tel quel.

use std::collections::{BTreeSet, HashMap};

use serde_json::{Value, json};

use super::offline_removal;
use crate::context::CoreContext;
use crate::octave::continuation::enrich::{self, EnrichState};
use crate::octave::extension::{gestures, music_extension};
use crate::octave::lists::pending_playlist::merge_playlist;
use crate::octave::net::{self, MusicCall};
use crate::octave::offline::book::learn_renames;
use crate::octave::offline::keep_items::{PLAN_BATCH, plans_by_id};
use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack};
use crate::octave::offline::sync_pass::LIKED_ID;
use crate::octave::offline::sync_plan::{WantedForm, source_version_of};
use crate::octave::track::TrackRef;

/// « Titres likés » gardés en entier (`LIKED_COLLECTION_KEY`) ; au-delà de 5 000 titres, on ne lit plus.
const LIKED_KEY: &str = "playlist:liked";
const LIKED_MAX_TRACKS: usize = 5_000;
const LIKED_PAGE: i64 = 200;

/// Les attentes du compte chez l'extension de musique, et l'extension elle-même ; `None` : illisibles.
pub struct Pending {
    pub plugin_id: String,
    pub items: Vec<Value>,
}

/// L'identifiant d'une playlist gardée, d'après la clé de sa collection.
pub fn library_target(collection_key: &str) -> Option<&str> {
    collection_key.strip_prefix("playlist:jf:")
}

/// `readPendingWith` : sans extension, sans route `pending`, ou refusées : `None`.
pub async fn read_pending(context: &CoreContext) -> Option<Pending> {
    let provider = music_extension(context).await?;
    provider.route("pending")?;
    let told = gestures::pending(context, &provider).await.ok()?;
    let items = told["items"].as_array().cloned().unwrap_or_default();
    learn_renames(context, &items);
    Some(Pending {
        plugin_id: provider.plugin_id,
        items,
    })
}

/// `externalsReadable` : les titres d'ailleurs que garde cette collection viennent-ils tous de
/// l'extension dont on a lu les attentes ? Sinon la playlist reste telle qu'elle est gardée.
fn externals_readable(collection: &KeptMusicCollection, pending: Option<&Pending>) -> bool {
    let mut externals = collection
        .track_keys
        .iter()
        .filter(|key| key.starts_with("ext:"))
        .peekable();
    if externals.peek().is_none() {
        return true;
    }
    pending.is_some_and(|pending| {
        let own = format!("ext:{}:", pending.plugin_id);
        externals.all(|key| key.starts_with(&own))
    })
}

async fn read_liked(context: &CoreContext) -> Option<Vec<TrackRef>> {
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let call = MusicCall::Liked {
            cursor: cursor.clone(),
            limit: Some(json!(LIKED_PAGE)),
        };
        let page = net::run(context, call).await.ok()?;
        out.extend(
            page.get("items")?
                .as_array()?
                .iter()
                .cloned()
                .filter_map(|value| serde_json::from_value::<TrackRef>(value).ok()),
        );
        cursor = page.get("cursor").and_then(Value::as_str).map(str::to_owned);
        if cursor.is_none() || out.len() >= LIKED_MAX_TRACKS {
            break;
        }
    }
    out.truncate(LIKED_MAX_TRACKS);
    Some(out)
}

/// Une playlist de la bibliothèque comme elle se montre : ses entrées, et ses attentes à leur place.
async fn read_library_playlist(context: &CoreContext, id: &str, pending: Option<&Pending>) -> Option<Vec<TrackRef>> {
    let detail = net::run(context, MusicCall::Playlist { id: id.to_owned() })
        .await
        .ok()?;
    let entries = detail.get("entries")?.as_array()?;
    let waiting = pending.map_or(&[][..], |pending| pending.items.as_slice());
    let tracks = merge_playlist(entries, waiting, id)
        .into_iter()
        .filter_map(|row| serde_json::from_value::<TrackRef>(row["track"].clone()).ok())
        .collect();
    with_kept_suggestions(context, id, tracks).await
}

/// Les suggestions d'Enrichir à garder (M-18, `enrich::kept_with_suggestions`), si le serveur sait enrichir. Un état
/// illisible ne donne RIEN (la règle laisse alors ce qui est gardé tel quel) : jamais une playlist relue sans elles,
/// qui ferait partir leurs copies.
async fn with_kept_suggestions(context: &CoreContext, id: &str, tracks: Vec<TrackRef>) -> Option<Vec<TrackRef>> {
    if !context.capabilities.server_has(enrich::CAPABILITY) {
        return Some(tracks);
    }
    let call = MusicCall::Enrich {
        id: id.to_owned(),
        op: "get".to_owned(),
        enabled: None,
        suggestion_id: None,
    };
    let state = net::run(context, call).await.ok()?;
    Some(enrich::kept_with_suggestions(tracks, &EnrichState::read(&state)))
}

/// Le contenu d'aujourd'hui des playlists gardées (celles de `only` s'il est donné).
pub async fn read_playlists(
    context: &CoreContext,
    collections: &[KeptMusicCollection],
    only: Option<&BTreeSet<String>>,
    pending: Option<&Pending>,
) -> HashMap<String, Vec<TrackRef>> {
    let mut out = HashMap::new();
    for collection in collections.iter().filter(|collection| collection.kind == "playlist") {
        let read = if collection.key == LIKED_KEY {
            if only.is_some_and(|only| !only.contains(LIKED_ID)) {
                continue;
            }
            read_liked(context).await
        } else if let Some(id) = library_target(&collection.key) {
            // Un titre vient d'en partir et l'avis « Annuler » est encore là : elle se relira quand il aura passé.
            let held = offline_removal::is_held(context, id);
            if held || only.is_some_and(|only| !only.contains(id)) || !externals_readable(collection, pending) {
                continue;
            }
            read_library_playlist(context, id, pending).await
        } else {
            None
        };
        if let Some(tracks) = read {
            out.insert(collection.key.clone(), tracks);
        }
    }
    out
}

/// La forme voulue aujourd'hui pour les titres de la bibliothèque gardés (le plan, par lots).
pub async fn read_wanted(context: &CoreContext, kept: &[KeptMusicTrack]) -> Vec<(String, WantedForm)> {
    let mut key_of: Vec<(String, String)> = Vec::new();
    for copy in kept.iter().filter(|copy| copy.origin == "library") {
        match key_of.iter_mut().find(|(id, _)| *id == copy.item_id) {
            Some(slot) => slot.1 = copy.track_key.clone(),
            None => key_of.push((copy.item_id.clone(), copy.track_key.clone())),
        }
    }
    let ids: Vec<String> = key_of.iter().map(|(id, _)| id.clone()).collect();
    let mut responses = Vec::new();
    for batch in ids.chunks(PLAN_BATCH) {
        match net::run(context, MusicCall::OfflinePlan { ids: batch.to_vec() }).await {
            Ok(response) => responses.push(response),
            // Plan refusé (droit retiré) ou serveur muet : la forme gardée ne bouge pas.
            Err(_) => return Vec::new(),
        }
    }
    let plans = plans_by_id(&responses);
    let mut out = Vec::new();
    for (id, key) in &key_of {
        if let Some(plan) = plans.get(id) {
            let variant = plan
                .get("variant")
                .and_then(Value::as_str)
                .unwrap_or("original")
                .to_owned();
            let preset = plan.get("preset").and_then(Value::as_str).map(str::to_owned);
            // La taille EXACTE du fichier d'aujourd'hui : un fichier remplacé (meilleure qualité) se voit là.
            // Lue comme un nombre JavaScript (`keep_items` aussi) : un entier peut arriver écrit en flottant.
            let expected_size = plan
                .get("expectedSize")
                .and_then(Value::as_f64)
                .filter(|size| *size > 0.0)
                .map(|size| size as i64);
            // Un Allégé : la version de sa source (`v=` du chemin), un fichier remplacé s'y voit.
            let source_version = plan
                .get("path")
                .and_then(Value::as_str)
                .and_then(source_version_of)
                .map(str::to_owned);
            out.push((
                key.clone(),
                WantedForm {
                    variant,
                    preset,
                    expected_size,
                    source_version,
                },
            ));
        }
    }
    out
}

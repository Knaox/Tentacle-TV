//! Un PASSAGE de la tenue à jour de la musique gardée — `syncRunner.ts` (le
//! passage), `syncInputs.ts` (les lectures), `autoSync.ts` (l'application) :
//! relire ce que l'appareil garde, le contenu d'aujourd'hui des playlists
//! gardées (« Titres likés » comprise) et la forme que le serveur veut pour les
//! titres de la bibliothèque, puis jouer la règle (`syncPlan`, parité) et
//! appliquer ses gestes — garder d'abord, réécrire ce qui retient, retirer en
//! dernier : jamais un titre sans fichier.
//!
//! - `full` : tout relire (ouverture, reconnexion) ; sinon `playlists` : celles-là
//!   seulement (un signal) ; ni l'un ni l'autre : la règle rejouée sur ce qui est su
//!   (un transfert fini — c'est là qu'une copie remplacée part).
//! - Une lecture qui échoue ne donne RIEN : la règle laisse alors ce qui est gardé.
//! - ⚠️ Pas encore : les attentes de l'extension (une playlist qui garde des titres
//!   d'ailleurs reste intacte, comme quand elles sont illisibles) et les jumeaux
//!   Jellyfin des titres d'ailleurs (`/api/music/match` : rien n'est remplacé).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::offline_keep::{OfflineKeepAsk, keep};
use super::queue::QueueEnv;
use crate::context::CoreContext;
use crate::octave::net::{self, MusicCall};
use crate::octave::offline::keep_items::{PLAN_BATCH, plans_by_id};
use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack};
use crate::octave::offline::rules::{MusicOfflineSurface, can_keep_track};
use crate::octave::offline::sync_plan::{SyncInputs, WantedForm, plan_sync};
use crate::octave::track::{Track, TrackRef};
use crate::offline::engine::music::library::OfflineMusicCollectionInput;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;

/// « Titres likés » gardés en entier (`LIKED_COLLECTION_KEY`) ; au-delà de 5 000 titres, on ne lit plus.
const LIKED_KEY: &str = "playlist:liked";
const LIKED_MAX_TRACKS: usize = 5_000;
const LIKED_PAGE: i64 = 200;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncRunAsk {
    pub surface: MusicOfflineSurface,
    #[serde(default)]
    pub full: bool,
    /// Les playlists à relire (leurs identifiants), un signal.
    #[serde(default)]
    pub playlists: Vec<String>,
    /// L'espace libre du disque, mesuré par l'hôte.
    pub free_bytes: i64,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncRunTold {
    pub kept: i64,
    pub removed: i64,
    pub collections: i64,
}

/// Ce que le passage d'avant a su (`SyncRunner.wanted`) : la règle rejouée s'en sert.
#[derive(Default)]
struct KeptSyncMemory {
    wanted: Vec<(String, WantedForm)>,
}

/// L'identifiant d'une playlist gardée, d'après la clé de sa collection.
fn library_target(collection_key: &str) -> Option<&str> {
    collection_key.strip_prefix("playlist:jf:")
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

/// Le contenu d'aujourd'hui d'une playlist de la bibliothèque, dans l'ordre de ses entrées.
async fn read_library_playlist(context: &CoreContext, id: &str) -> Option<Vec<TrackRef>> {
    let detail = net::run(context, MusicCall::Playlist { id: id.to_owned() })
        .await
        .ok()?;
    let mut entries: Vec<&Value> = detail.get("entries")?.as_array()?.iter().collect();
    entries.sort_by(|a, b| {
        let at = |entry: &Value| entry.get("position").and_then(Value::as_f64).unwrap_or(0.0);
        at(a).partial_cmp(&at(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    Some(
        entries
            .iter()
            .filter_map(|entry| entry.get("track").cloned())
            .filter_map(|value| serde_json::from_value::<TrackRef>(value).ok())
            .collect(),
    )
}

async fn read_playlists(
    context: &CoreContext,
    collections: &[KeptMusicCollection],
    only: Option<&[String]>,
) -> HashMap<String, Vec<TrackRef>> {
    let mut out = HashMap::new();
    for collection in collections.iter().filter(|collection| collection.kind == "playlist") {
        let read = if collection.key == LIKED_KEY {
            if only.is_some_and(|only| !only.iter().any(|id| id == "liked")) {
                continue;
            }
            read_liked(context).await
        } else if let Some(id) = library_target(&collection.key) {
            // Sans les attentes de l'extension, une playlist qui garde des titres d'ailleurs reste intacte.
            let externals = collection.track_keys.iter().any(|key| key.starts_with("ext:"));
            if externals || only.is_some_and(|only| !only.iter().any(|wanted| wanted == id)) {
                continue;
            }
            read_library_playlist(context, id).await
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
async fn read_wanted(context: &CoreContext, kept: &[KeptMusicTrack]) -> Vec<(String, WantedForm)> {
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
            let expected_size = plan.get("expectedSize").and_then(Value::as_i64);
            out.push((
                key.clone(),
                WantedForm {
                    variant,
                    preset,
                    expected_size,
                },
            ));
        }
    }
    out
}

async fn music(context: &CoreContext, intent: OfflineMusicIntent) -> Option<OfflineMusicAnswer> {
    music_handle::handle(context, intent).await.ok()
}

pub async fn run(context: &CoreContext, ask: OfflineSyncRunAsk) -> OfflineSyncRunTold {
    let Some(OfflineMusicAnswer::MusicList(listed)) = music(context, OfflineMusicIntent::MusicList).await else {
        return OfflineSyncRunTold::default();
    };
    let kept: Vec<KeptMusicTrack> = listed.tracks.into_iter().map(|track| track.track).collect();
    if kept.is_empty() && listed.collections.is_empty() {
        return OfflineSyncRunTold::default();
    }
    let reads_playlists = ask.full || !ask.playlists.is_empty();
    let playlists = if reads_playlists {
        let only = (!ask.full).then_some(ask.playlists.as_slice());
        read_playlists(context, &listed.collections, only).await
    } else {
        HashMap::new()
    };
    if ask.full {
        let wanted = read_wanted(context, &kept).await;
        context.with_state(|memory: &mut KeptSyncMemory| memory.wanted = wanted);
    }
    let wanted = context.read_state(|memory: &KeptSyncMemory| memory.wanted.clone());
    let book = ask.env.book();
    let twins: HashMap<String, TrackRef> = HashMap::new();
    let input = SyncInputs {
        kept: &kept,
        collections: &listed.collections,
        playlists: &playlists,
        twins: &twins,
        wanted: &wanted,
    };
    let actions = plan_sync(&input, |track: &Track| can_keep_track(track, &ask.surface, &book));
    let mut told = OfflineSyncRunTold::default();
    if !actions.keep.is_empty() {
        let keep_ask = OfflineKeepAsk {
            tracks: actions.keep.clone(),
            collection: None,
            free_bytes: ask.free_bytes,
            surface: None,
            env: ask.env.clone(),
        };
        told.kept = keep(context, keep_ask).await.count;
    }
    if !actions.save_collections.is_empty() || !actions.remove_collections.is_empty() {
        let save = actions
            .save_collections
            .iter()
            .map(|collection| OfflineMusicCollectionInput {
                key: collection.key.clone(),
                kind: collection.kind.clone(),
                title: collection.title.clone(),
                subtitle: collection.subtitle.clone(),
                cover_item_id: collection.cover_item_id.clone(),
                track_keys: collection.track_keys.clone(),
            })
            .collect();
        let intent = OfflineMusicIntent::MusicSaveCollections {
            save,
            remove: actions.remove_collections.clone(),
        };
        if music(context, intent).await.is_some() {
            told.collections = (actions.save_collections.len() + actions.remove_collections.len()) as i64;
        }
    }
    if !actions.remove_file_ids.is_empty() {
        let intent = OfflineMusicIntent::MusicRemove {
            file_ids: actions.remove_file_ids.clone(),
            collection_key: None,
        };
        if music(context, intent).await.is_some() {
            told.removed = actions.remove_file_ids.len() as i64;
        }
    }
    told
}

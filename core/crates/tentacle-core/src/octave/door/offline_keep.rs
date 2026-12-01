//! Garder de la musique sur cet appareil, tel que la porte le traverse —
//! `music/keepItems.ts`, `music/keepActions.ts` (`keepTracks`),
//! `music/deviceModel.ts`, `music/keptStorage.ts`. Toujours au nom du COMPTE
//! DE L'APPAREIL : le moteur hors ligne le tient (`writer`), jamais un profil.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::queue::QueueEnv;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::extension::music_extension;
use crate::octave::net::{self, MusicCall};
use crate::octave::offline::device_model::{DeviceModel, bytes_on_disk, collection_bytes, device_model};
use crate::octave::offline::keep_items::{ExternalKeepRoute, PLAN_BATCH, keep_items_for, library_ids_of, plans_by_id};
use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack, track_fraction, track_stage};
use crate::octave::offline::rules::{MusicOfflineSurface, can_keep_track};
use crate::octave::playability::is_track_unavailable;
use crate::octave::track::TrackRef;
use crate::offline::engine::music::keep::OfflineMusicKeepItem;
use crate::offline::engine::music::library::OfflineMusicCollectionInput;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;

/// L'extension et sa route `offline`, telles qu'un essai les donne.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeepExternalRoute {
    pub plugin_id: String,
    pub route: String,
}

/// Le lot à mettre en file, d'après les titres et les réponses du plan (règle pure).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeepItemsAsk {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    /// Les réponses du plan du serveur (`{ tracks: [...] }`), dans l'ordre.
    #[ts(type = "Array<unknown>")]
    pub plans: Vec<Value>,
    #[serde(default)]
    #[ts(optional)]
    pub external: Option<KeepExternalRoute>,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeepItemsTold {
    /// Les identifiants Jellyfin à demander au plan.
    pub ids: Vec<String>,
    pub items: Vec<OfflineMusicKeepItem>,
}

pub fn keep_items(ask: &OfflineKeepItemsAsk) -> OfflineKeepItemsTold {
    let external = ask.external.as_ref().map(|route| ExternalKeepRoute {
        plugin_id: route.plugin_id.clone(),
        route: route.route.clone(),
    });
    OfflineKeepItemsTold {
        ids: library_ids_of(&ask.tracks),
        items: keep_items_for(
            &ask.tracks,
            &plans_by_id(&ask.plans),
            external.as_ref(),
            &ask.env.book(),
        ),
    }
}

/// Un album ou une playlist gardés en entier, ou `track` : un titre gardé seul.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeepCollection {
    pub key: String,
    /// « album », « playlist » ou « track ».
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    /// TOUS ses titres, dans leur ordre.
    pub track_keys: Vec<String>,
}

/// « Garder hors ligne » : le plan du serveur par lots, le lot, la mise en file.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeepAsk {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    #[serde(default)]
    #[ts(optional)]
    pub collection: Option<KeepCollection>,
    /// L'espace libre du disque, mesuré par l'hôte.
    pub free_bytes: i64,
    /// La portée : ce qu'elle refuse d'avance ne part pas, et compte parmi les refus (`useKeepGestures`).
    #[serde(default)]
    #[ts(optional)]
    pub surface: Option<MusicOfflineSurface>,
    #[serde(default)]
    pub env: QueueEnv,
}

/// `KeepOutcome` : « queued » (`count`, `refused`), « noSpace » (`neededBytes`) ou « failed ».
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeepTold {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    pub count: i64,
    pub refused: i64,
    pub needed_bytes: i64,
}

fn failed() -> OfflineKeepTold {
    OfflineKeepTold {
        kind: "failed",
        ..OfflineKeepTold::default()
    }
}

/// Le plan du serveur, par lots de 200.
async fn plan_library(context: &CoreContext, ids: &[String]) -> Result<Vec<Value>, Refusal> {
    let mut responses = Vec::new();
    for batch in ids.chunks(PLAN_BATCH) {
        let call = MusicCall::OfflinePlan { ids: batch.to_vec() };
        responses.push(net::run(context, call).await?);
    }
    Ok(responses)
}

/// `keepTracks` : une erreur en route (pas de compte de l'appareil, plan refusé) est un « failed ».
pub async fn keep(context: &CoreContext, ask: OfflineKeepAsk) -> OfflineKeepTold {
    let book = ask.env.book();
    // Ce que la portée refuse d'avance (un titre d'ailleurs sans le droit de l'extension) ne part pas ;
    // un titre indisponible n'est jamais tenté — ce n'est pas un refus à dire.
    let (tracks, refused_ahead) = match &ask.surface {
        None => (ask.tracks.clone(), 0),
        Some(surface) => {
            let keepable: Vec<TrackRef> = ask
                .tracks
                .iter()
                .filter(|track| can_keep_track(track, surface, &book))
                .cloned()
                .collect();
            let refused = ask
                .tracks
                .iter()
                .filter(|track| !is_track_unavailable(track, &book) && !can_keep_track(track, surface, &book))
                .count() as i64;
            (keepable, refused)
        }
    };
    if tracks.is_empty() {
        return failed();
    }
    let ids = library_ids_of(&tracks);
    let plans = if ids.is_empty() {
        Vec::new()
    } else {
        match plan_library(context, &ids).await {
            Ok(plans) => plans,
            Err(_) => return failed(),
        }
    };
    let provider = music_extension(context).await;
    let external = ExternalKeepRoute::of(provider.as_ref());
    let items = keep_items_for(&tracks, &plans_by_id(&plans), external.as_ref(), &book);
    if items.is_empty() {
        return failed();
    }
    let count = items.len() as i64;
    let collection = ask.collection.map(|collection| OfflineMusicCollectionInput {
        key: collection.key,
        kind: collection.kind,
        title: collection.title,
        subtitle: collection.subtitle,
        cover_item_id: None,
        track_keys: collection.track_keys,
    });
    let intent = OfflineMusicIntent::MusicEnqueue {
        items,
        free_bytes: ask.free_bytes,
        margin_bytes: None,
        collection,
    };
    match music_handle::handle(context, intent).await {
        Ok(OfflineMusicAnswer::MusicEnqueue(outcome)) if !outcome.accepted => OfflineKeepTold {
            kind: "noSpace",
            needed_bytes: outcome.needed_bytes,
            ..OfflineKeepTold::default()
        },
        Ok(OfflineMusicAnswer::MusicEnqueue(_)) => {
            // La pochette de chaque titre gardé, posée par le moteur (au mieux, en tâche de fond).
            crate::offline::music_covers::spawn(context);
            OfflineKeepTold {
                kind: "queued",
                count,
                refused: tracks.len() as i64 - count + refused_ahead,
                needed_bytes: 0,
            }
        }
        _ => failed(),
    }
}

/// « Sur cet appareil » : le modèle, et la place d'une collection ou de copies.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineDeviceAsk {
    pub kept: Vec<KeptMusicTrack>,
    #[serde(default)]
    pub collections: Vec<KeptMusicCollection>,
    /// Le début de l'adresse locale d'une pochette gardée ; absent : aucune pochette locale.
    #[serde(default)]
    #[ts(optional)]
    pub cover_prefix: Option<String>,
    #[serde(default)]
    pub complete_only: bool,
    /// Une clé montrée aujourd'hui → la clé de sa copie (renommages).
    #[serde(default)]
    pub aliases: HashMap<String, String>,
    /// Les clés d'une collection : sa place (`collectionBytes`).
    #[serde(default)]
    #[ts(optional)]
    pub keys: Option<Vec<String>>,
    /// Des copies : la place qu'elles rendraient (`bytesOnDisk`).
    #[serde(default)]
    #[ts(optional)]
    pub file_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineDeviceTold {
    pub model: DeviceModel,
    /// La marque de chaque titre gardé (par sa clé) : où en est sa copie, et sa part reçue.
    pub marks: BTreeMap<String, KeptMark>,
    pub collection_bytes: Option<i64>,
    pub freed_bytes: Option<i64>,
}

/// La marque d'un titre gardé (`trackStage`, `trackFraction`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptMark {
    /// « waiting », « preparing », « transferring », « complete », « failed » (jamais « none » : la copie existe).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub stage: crate::wire::FixedStr,
    pub fraction: f64,
}

pub fn device(ask: &OfflineDeviceAsk) -> OfflineDeviceTold {
    let mut marks = BTreeMap::new();
    for copy in &ask.kept {
        let mark = KeptMark {
            stage: track_stage(Some(copy)),
            fraction: track_fraction(copy),
        };
        marks.insert(copy.track_key.clone(), mark);
    }
    OfflineDeviceTold {
        marks,
        model: device_model(
            &ask.kept,
            &ask.collections,
            ask.cover_prefix.as_deref(),
            ask.complete_only,
            &ask.aliases,
        ),
        collection_bytes: ask.keys.as_ref().map(|keys| collection_bytes(keys, &ask.kept)),
        freed_bytes: ask
            .file_ids
            .as_ref()
            .map(|ids| bytes_on_disk(ask.kept.iter().filter(|copy| ids.contains(&copy.file_id)))),
    }
}

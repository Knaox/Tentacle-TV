//! Le bouton « Garder hors ligne » d'un album ou d'une playlist, en UNE
//! question — `KeepCollectionButton.tsx` : où en est la collection
//! (`collectionSummary`), peut-on la garder (`canKeepTrack`), les titres qui
//! manquent, la place qu'elle prend (`collectionBytes`) et celle que son
//! retrait rendrait (`ownCopies` → `bytesOnDisk`). Chaque règle est celle de
//! sa parité ; ici elles ne sont que composées.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::queue::QueueEnv;
use crate::octave::offline::device_model::{bytes_on_disk, collection_bytes};
use crate::octave::offline::kept::{
    KeptMusicCollection, KeptMusicTrack, KeptSummary, by_key, collection_summary, own_copies,
};
use crate::octave::offline::rules::{MusicOfflineSurface, can_keep_track};
use crate::octave::track::TrackRef;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineCollectionAsk {
    /// La clé de la collection (`album:<clé>`, `playlist:<clé>`).
    pub whole_key: String,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    pub surface: MusicOfflineSurface,
    pub kept: Vec<KeptMusicTrack>,
    #[serde(default)]
    pub collections: Vec<KeptMusicCollection>,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineCollectionTold {
    pub summary: KeptSummary,
    /// Au moins un titre peut être gardé.
    pub keepable: bool,
    /// Les titres gardables qui ne sont pas sur l'appareil (retirés un à un, ajoutés depuis) : leurs places.
    pub missing: Vec<usize>,
    /// La place de la collection sur l'appareil.
    pub bytes: i64,
    /// Ce que le retrait emporterait : les copies que rien d'autre ne retient.
    pub own_file_ids: Vec<i64>,
    /// … et la place qu'il rendrait.
    pub freed_bytes: i64,
}

pub fn collection(ask: &OfflineCollectionAsk) -> OfflineCollectionTold {
    let book = ask.env.book();
    let index = by_key(&ask.kept);
    let keys: Vec<String> = ask.tracks.iter().map(|track| track.key().to_owned()).collect();
    let whole_kept = ask.collections.iter().any(|kept| kept.key == ask.whole_key);
    let can_keep: Vec<bool> = ask
        .tracks
        .iter()
        .map(|track| can_keep_track(track, &ask.surface, &book))
        .collect();
    let missing = keys
        .iter()
        .enumerate()
        .filter(|(at, key)| can_keep[*at] && !index.contains_key(key.as_str()))
        .map(|(at, _)| at)
        .collect();
    let own = own_copies(&keys, &index, &ask.collections, &ask.whole_key);
    OfflineCollectionTold {
        summary: collection_summary(&keys, &index, whole_kept),
        keepable: can_keep.iter().any(|can| *can),
        missing,
        bytes: collection_bytes(&keys, &ask.kept),
        own_file_ids: own.iter().map(|copy| copy.file_id).collect(),
        freed_bytes: bytes_on_disk(own.iter().copied()),
    }
}

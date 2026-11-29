//! Le hors ligne de la musique, tel qu'il traverse la porte.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::queue::QueueEnv;
use crate::octave::offline::kept::{
    KeptMusicCollection, KeptMusicTrack, KeptStages, KeptSummary, by_key, collection_stages, collection_summary,
    kept_bytes, kept_transfers_running, own_copies,
};
use crate::octave::offline::kept_track::{kept_source, kept_to_track};
use crate::octave::offline::rules::{
    MusicOfflineInputs, MusicOfflineSurface, OfflineSwitchInputs, ServerPacing, can_keep_track, music_offline_surface,
    offline_switch_of, order_device_collections, playable_now, playable_queue, ready_in_words, server_pacing_of,
    track_state,
};
use crate::octave::offline::sync_plan::{SyncActions, SyncInputs, WantedForm, plan_sync};
use crate::octave::playability::is_track_unavailable;
use crate::octave::track::{Track, TrackRef};

/// Ce que l'interface montre de la musique gardée, et l'état d'un titre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSurfaceAsk {
    pub inputs: MusicOfflineInputs,
    /// Un titre : peut-il être gardé, et quelle marque porte-t-il ?
    #[serde(default)]
    #[ts(optional, type = "Record<string, unknown>")]
    pub track: Option<TrackRef>,
    /// Où en est sa copie (« none », « waiting », « preparing », « transferring », « complete », « failed »).
    #[serde(default)]
    #[ts(optional)]
    pub kept_stage: Option<String>,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSurfaceTold {
    pub surface: MusicOfflineSurface,
    /// Le titre donné peut être gardé ; `null` sans titre.
    pub can_keep: Option<bool>,
    /// « kept », « keeping », « keepFailed », « library », « cloud » ou « unavailable » ; `null` sans titre.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub track_state: Option<crate::wire::FixedStr>,
}

pub fn surface(ask: &OfflineSurfaceAsk) -> OfflineSurfaceTold {
    let surface = music_offline_surface(&ask.inputs);
    let book = ask.env.book();
    let stage = ask.kept_stage.as_deref().unwrap_or("none");
    OfflineSurfaceTold {
        can_keep: ask.track.as_deref().map(|track| can_keep_track(track, &surface, &book)),
        track_state: ask.track.as_deref().map(|track| {
            track_state(
                track.text("availability").unwrap_or(""),
                track.truthy("jellyfinId"),
                stage,
                is_track_unavailable(track, &book),
            )
        }),
        surface,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineSwitchTold {
    /// « goOffline », « goOnline », « retry » ; `null` : aucun geste.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub kind: Option<crate::wire::FixedStr>,
}

pub fn switch(inputs: &OfflineSwitchInputs) -> OfflineSwitchTold {
    OfflineSwitchTold {
        kind: offline_switch_of(inputs),
    }
}

/// Où en est la musique gardée du compte.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeptAsk {
    pub tracks: Vec<KeptMusicTrack>,
    pub now: f64,
    /// Les clés des titres d'une collection (album, playlist) : son résumé en sort.
    #[serde(default)]
    #[ts(optional)]
    pub keys: Option<Vec<String>>,
    /// La collection a été gardée EN ENTIER (défaut : oui).
    #[serde(default)]
    #[ts(optional)]
    pub whole_kept: Option<bool>,
    /// Pour savoir ce que retirer la collection `wholeKey` emporterait.
    #[serde(default)]
    pub collections: Vec<KeptMusicCollection>,
    #[serde(default)]
    #[ts(optional)]
    pub whole_key: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeptCollection {
    pub summary: KeptSummary,
    pub stages: KeptStages,
    /// Les copies que retirer la collection emporterait (rien d'autre ne les retient).
    pub own_file_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineReady {
    /// La clé i18n (`musicOffline`) : « prêt dans ~40 min », « prêt dans ~2 h ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineKeptTold {
    /// La place occupée (octets sur le disque).
    pub bytes: i64,
    /// Des titres partent en ce moment.
    pub transfers_running: bool,
    /// Le serveur prépare les titres à son rythme (503 + `Retry-After`) : pas une coupure.
    pub pacing: ServerPacing,
    pub ready: Option<OfflineReady>,
    pub collection: Option<OfflineKeptCollection>,
}

pub fn kept(ask: &OfflineKeptAsk) -> OfflineKeptTold {
    let index = by_key(&ask.tracks);
    let pacing = server_pacing_of(Some(&ask.tracks), ask.now);
    let ready = pacing.ready_in_ms.as_ref().and_then(Value::as_f64).map(|ms| {
        let (key, count) = ready_in_words(ms);
        OfflineReady { key, count }
    });
    OfflineKeptTold {
        bytes: kept_bytes(&ask.tracks),
        transfers_running: kept_transfers_running(&ask.tracks),
        pacing,
        ready,
        collection: ask.keys.as_ref().map(|keys| OfflineKeptCollection {
            summary: collection_summary(keys, &index, ask.whole_kept.unwrap_or(true)),
            stages: collection_stages(keys, &index),
            own_file_ids: ask.whole_key.as_deref().map(|whole| {
                own_copies(keys, &index, &ask.collections, whole)
                    .iter()
                    .map(|copy| copy.file_id)
                    .collect()
            }),
        }),
    }
}

/// Ce qui s'écoute sans réseau.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflinePlayableAsk {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    /// Le titre touché.
    pub index: i64,
    pub offline: bool,
    pub kept: Vec<KeptMusicTrack>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflinePlayableTold {
    /// La file à lancer ; `null` : rien à lire.
    #[ts(type = "Array<Record<string, unknown>> | null")]
    pub tracks: Option<Vec<TrackRef>>,
    pub index: Option<usize>,
    /// Pour chaque titre donné : se lit-il maintenant ?
    pub playable: Vec<bool>,
}

pub fn playable(ask: &OfflinePlayableAsk) -> OfflinePlayableTold {
    let index = by_key(&ask.kept);
    let queue = playable_queue(&ask.tracks, ask.index, ask.offline, &index);
    let (tracks, start) = queue.map_or((None, None), |(tracks, start)| (Some(tracks), Some(start)));
    OfflinePlayableTold {
        tracks,
        index: start,
        playable: ask
            .tracks
            .iter()
            .map(|track| playable_now(track.key(), ask.offline, &index))
            .collect(),
    }
}

/// L'ordre des collections de « Sur cet appareil ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineOrderAsk {
    /// Les clés des collections gardées, dans l'ordre d'avant.
    pub collections: Vec<String>,
    /// Les clés de rubrique dans l'ordre affiché en ligne.
    pub library_order: Vec<String>,
}

pub fn order(ask: &OfflineOrderAsk) -> Vec<usize> {
    order_device_collections(&ask.collections, &ask.library_order)
}

/// La tenue à jour de la musique gardée : ce que l'appareil garde, ce que le serveur dit maintenant.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncAsk {
    pub kept: Vec<KeptMusicTrack>,
    pub collections: Vec<KeptMusicCollection>,
    /// Le contenu ACTUEL des playlists gardées, par clé de collection ; absente : non relue → intacte.
    #[ts(type = "Record<string, Array<Record<string, unknown>>>")]
    pub playlists: HashMap<String, Vec<TrackRef>>,
    /// Ce qu'EST aujourd'hui un titre d'ailleurs, par clé `ext:`.
    #[ts(type = "Record<string, Record<string, unknown>>")]
    pub twins: HashMap<String, TrackRef>,
    /// La forme voulue par le serveur pour un titre de la bibliothèque, dans l'ordre.
    pub wanted: Vec<(String, WantedForm)>,
    /// Ce que le compte peut garder (`offlineSurface`).
    pub surface: MusicOfflineSurface,
    #[serde(default)]
    pub env: QueueEnv,
}

pub fn sync(ask: &OfflineSyncAsk) -> SyncActions {
    let book = ask.env.book();
    let input = SyncInputs {
        kept: &ask.kept,
        collections: &ask.collections,
        playlists: &ask.playlists,
        twins: &ask.twins,
        wanted: &ask.wanted,
    };
    plan_sync(&input, |track: &Track| can_keep_track(track, &ask.surface, &book))
}

/// D'où tirer un titre gardé, et le titre tel que l'interface le montrait.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSourceAsk {
    pub kept: KeptMusicTrack,
    pub user_id: String,
    /// Le fichier sur l'appareil (mobile : le moteur vit dans le même processus).
    #[serde(default)]
    #[ts(optional)]
    pub local_uri: Option<String>,
    /// L'adresse locale de sa pochette, si elle est sur le disque.
    #[serde(default)]
    #[ts(optional)]
    pub local_cover: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineSourceTold {
    /// La source de la copie gardée (`PlaybackSource`).
    #[ts(type = "Record<string, unknown>")]
    pub source: Value,
    /// Le titre relu de sa fiche gardée.
    #[ts(type = "Record<string, unknown>")]
    pub track: Track,
}

pub fn source(ask: &OfflineSourceAsk) -> OfflineSourceTold {
    OfflineSourceTold {
        source: kept_source(&ask.kept, &ask.user_id, ask.local_uri.as_deref()),
        track: kept_to_track(&ask.kept, ask.local_cover.as_deref()),
    }
}

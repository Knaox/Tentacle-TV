//! La musique GARDÉE sur cet appareil — `useOfflineSurface`, `useKeptMusic`, `keepMusic.ts` : la
//! portée et ce que le compte de l'appareil garde (`octave.offlineLive`, lus par le cœur), où en est
//! une collection (`offlineCollection`), « Garder » (`offlineKeep`) et « Retirer » (`musicRemove` du
//! hors ligne). Relue aux nouvelles du moteur des transferts ; au plus une fois par seconde pendant
//! qu'ils avancent. Toujours au nom du COMPTE DE L'APPAREIL : le moteur le tient, jamais un profil.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_client::{OfflineEvent, OfflineIntent};
use tentacle_gpui_kit::{components, engine, t};

use super::door;
use super::models::Track;
pub use super::offline_collection::collection;

/// L'espace libre quand l'hôte ne le dit pas (la feuille des films fait de même) : le moteur ne
/// refuse pas d'avance, le disque dira. La mesure du disque vit dans la crate du hors ligne.
const UNKNOWN_FREE: i64 = i64::MAX / 4;
const PROGRESS_PACE: Duration = Duration::from_secs(1);

/// Ce que l'interface lit.
#[derive(Clone, Default)]
pub struct Kept {
    /// La porte : compte de l'appareil, droit `keepOffline`, jamais un profil.
    pub visible: bool,
    pub surface: Value,
    pub tracks: Value,
    pub collections: Value,
    /// Des titres partent.
    pub running: bool,
    /// Octets sur le disque.
    pub bytes: i64,
    /// La marque de chaque titre gardé (« waiting », « preparing », « transferring », « complete »,
    /// « failed »), par clé de titre, et son avancée.
    pub marks: HashMap<String, (String, f32)>,
    /// Le fichier de chaque titre gardé, par clé (un retrait d'un titre seul).
    pub files: HashMap<String, i64>,
}

#[derive(Default)]
struct OfflineMusic {
    kept: Option<Kept>,
    generation: u64,
    loading: bool,
    /// Une relecture demandée pendant qu'une autre courait : elle repart à la fin (jamais perdue).
    again: bool,
    last_progress: Option<Instant>,
}

impl Global for OfflineMusic {}

fn poke(cx: &mut App) {
    crate::components::fade::poke(cx);
}

/// Relit tout (portée, titres gardés, transferts).
pub fn reload(cx: &mut App) {
    let state = cx.default_global::<OfflineMusic>();
    if state.loading {
        state.again = true;
        return;
    }
    state.loading = true;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let live = door::ask(&client, json!({ "type": "offlineLive", "native": true }))
            .await
            .ok();
        let mut kept = live.as_ref().map(|live| Kept {
            visible: live["surface"]["visible"].as_bool().unwrap_or(false),
            surface: live["surface"].clone(),
            tracks: live["tracks"].clone(),
            collections: live["collections"].clone(),
            running: false,
            bytes: 0,
            marks: HashMap::new(),
            files: HashMap::new(),
        });
        if let Some(kept) = kept.as_mut() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |elapsed| elapsed.as_millis() as f64);
            let ask = json!({ "type": "offlineKept", "tracks": kept.tracks, "now": now });
            if let Ok(told) = door::ask(&client, ask).await {
                kept.running = told["transfersRunning"].as_bool().unwrap_or(false);
                kept.bytes = told["bytes"].as_i64().unwrap_or(0);
            }
            let ask = json!({ "type": "offlineDevice", "kept": kept.tracks, "collections": kept.collections });
            if let Ok(told) = door::ask(&client, ask).await
                && let Some(marks) = told["marks"].as_object()
            {
                kept.marks = marks
                    .iter()
                    .map(|(key, mark)| {
                        let stage = mark["stage"].as_str().unwrap_or("waiting").to_owned();
                        (key.clone(), (stage, mark["fraction"].as_f64().unwrap_or(0.0) as f32))
                    })
                    .collect();
            }
            kept.files = kept
                .tracks
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|copy| Some((copy["trackKey"].as_str()?.to_owned(), copy["fileId"].as_i64()?)))
                .collect();
        }
        cx.update(|cx| {
            // Les copies complètes, au lecteur (la copie gardée d'abord).
            if let Some(tracks) = kept
                .as_ref()
                .filter(|kept| kept.visible)
                .map(|kept| kept.tracks.clone())
            {
                super::kept_sources::sync(&tracks, cx);
            }
            let state = cx.default_global::<OfflineMusic>();
            state.loading = false;
            state.kept = kept;
            state.generation += 1;
            let again = std::mem::take(&mut state.again);
            poke(cx);
            if again {
                reload(cx);
            }
        });
    })
    .detach();
}

/// Une nouvelle du moteur des transferts.
pub fn on_event(event: &OfflineEvent, cx: &mut App) {
    match event {
        OfflineEvent::Progress { .. } => {
            let state = cx.default_global::<OfflineMusic>();
            if state.last_progress.is_some_and(|at| at.elapsed() < PROGRESS_PACE) {
                return;
            }
            state.last_progress = Some(Instant::now());
            reload(cx);
        }
        _ => reload(cx),
    }
}

/// La musique gardée ; la première lecture part d'ici.
pub fn kept(cx: &mut App) -> Option<Kept> {
    let state = cx.default_global::<OfflineMusic>();
    if state.kept.is_none() && !state.loading {
        reload(cx);
        return None;
    }
    state.kept.clone()
}

pub(super) fn raw_tracks(tracks: &[Track]) -> Vec<Value> {
    tracks.iter().map(|track| track.raw.clone()).collect()
}

/// « Garder » : le plan, le lot, la mise en file ; l'issue dite par un avis (`useKeepGestures`).
pub fn keep(tracks: &[Track], collection: Value, cx: &mut App) {
    let surface = cx
        .default_global::<OfflineMusic>()
        .kept
        .as_ref()
        .map(|kept| kept.surface.clone());
    let ask = json!({ "type": "offlineKeep", "tracks": raw_tracks(tracks), "collection": collection,
        "freeBytes": UNKNOWN_FREE, "surface": surface });
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = door::ask(&client, ask).await.ok();
        cx.update(|cx| {
            let told = told.unwrap_or_default();
            let message = match told["kind"].as_str() {
                Some("queued") => {
                    let (count, refused) = (
                        told["count"].as_i64().unwrap_or(0),
                        told["refused"].as_i64().unwrap_or(0),
                    );
                    let queued = t!("musicOffline:queued", count = count);
                    if refused > 0 {
                        format!("{queued} · {}", t!("musicOffline:refusedSome", count = refused))
                    } else {
                        queued
                    }
                }
                Some("noSpace") => t!("musicOffline:noSpace", needed = size(told["neededBytes"].as_i64())),
                _ => t!("musicOffline:failedAll"),
            };
            components::toast::show(cx, message);
            reload(cx);
        });
    })
    .detach();
}

/// « Retirer » : les copies que rien d'autre ne retient, puis la collection.
pub fn remove(file_ids: Vec<i64>, collection_key: Option<String>, cx: &mut App) {
    let intent = json!({ "type": "musicRemove", "fileIds": file_ids, "collectionKey": collection_key });
    let Ok(intent) = serde_json::from_value::<OfflineIntent>(intent) else {
        return;
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let done = client.ask(intent).await.is_ok();
        cx.update(|cx| {
            components::toast::show(
                cx,
                t!(if done {
                    "musicOffline:removed"
                } else {
                    "musicOffline:failedAll"
                }),
            );
            reload(cx);
        });
    })
    .detach();
}

/// Une taille écrite comme le web (`formatBytes`).
pub fn size(bytes: Option<i64>) -> String {
    crate::components::bytes::bytes(bytes, tentacle_gpui_kit::i18n::current_lang().code() == "fr")
}

/// Le tour de la musique gardée (une vue relit quand il change).
pub fn generation(cx: &App) -> u64 {
    cx.try_global::<OfflineMusic>().map_or(0, |state| state.generation)
}

/// La marque d'un titre gardé, sans rien demander (une rangée) ; `None` hors de la porte ou pas gardé.
pub fn mark_of(track_key: &str, cx: &App) -> Option<(String, f32)> {
    let kept = cx.try_global::<OfflineMusic>()?.kept.as_ref()?;
    if !kept.visible {
        return None;
    }
    kept.marks.get(track_key).cloned()
}

/// « Garder hors ligne » d'un titre seul : RETENU pour lui-même (`track:<clé>`, collection « track »).
pub fn keep_track(track: &Track, cx: &mut App) {
    let collection = json!({ "key": format!("track:{}", track.key), "kind": "track", "title": track.title,
        "subtitle": Value::Null, "trackKeys": [track.key] });
    keep(std::slice::from_ref(track), collection, cx);
}

/// « Retirer de cet appareil » d'un titre seul.
pub fn remove_track(track_key: &str, cx: &mut App) {
    let file = cx
        .try_global::<OfflineMusic>()
        .and_then(|state| state.kept.as_ref()?.files.get(track_key).copied());
    if let Some(file) = file {
        remove(vec![file], Some(format!("track:{track_key}")), cx);
    }
}

/// La porte du hors ligne est-elle ouverte (sans rien demander) ?
pub fn visible(cx: &App) -> bool {
    cx.try_global::<OfflineMusic>()
        .and_then(|state| state.kept.as_ref())
        .is_some_and(|kept| kept.visible)
}

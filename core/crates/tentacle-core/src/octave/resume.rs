//! La REPRISE d'une session quittée, pure — `octave/octaveResume.ts` : ce que
//! l'appareil garde du lecteur en fermant (la file autour du titre en cours,
//! sa position, l'aléatoire et la répétition) et ce qu'il en refait au
//! lancement — le titre dans la barre, EN PAUSE, à sa place.
//!
//! Aucune URL de source n'est gardée (signées, éphémères) : seulement les
//! titres tels que les listes les montrent.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js;
use super::queue::{QueueItem, QueueState, QueueUids, RepeatMode};
use super::track::{Track, TrackRef};

/// La file gardée : au plus tant de titres, autour du titre en cours.
pub const RESUME_MAX_TRACKS: i64 = 200;
/// Combien de titres déjà passés on garde avant le titre en cours.
const RESUME_HISTORY: i64 = 20;

/// Ce que l'appareil garde — la forme de `SavedPlayback`, qui vit dans le
/// stockage de l'appareil : ses noms ne changent jamais.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct SavedPlayback {
    pub v: u8,
    /// L'ordre de LECTURE.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    /// Le titre en cours dans `tracks`.
    pub cursor: i64,
    /// L'ordre du contexte (indices dans `tracks`).
    pub original: Vec<usize>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub context_id: Option<String>,
    /// `null` : une position illisible (le TypeScript écrivait `NaN`, que JSON rend `null`).
    pub position_ms: Option<i64>,
}

/// Ce qu'on garde d'un lecteur (`None` : rien en cours, rien à garder).
/// `has_current` : l'instantané porte un titre (`snapshot.current`).
pub fn save_playback(queue: &QueueState, has_current: bool, position_ms: f64, max: i64) -> Option<SavedPlayback> {
    let len = queue.items.len() as i64;
    if !has_current || queue.cursor < 0 || queue.cursor >= len {
        return None;
    }
    let start = (queue.cursor - RESUME_HISTORY).min(len - max).max(0);
    let (from, to) = js::slice_bounds(queue.items.len(), start, start.saturating_add(max));
    let kept = &queue.items[from..to];
    let index: HashMap<&str, usize> = kept
        .iter()
        .enumerate()
        .map(|(i, item)| (item.uid.as_str(), i))
        .collect();
    let rounded = if position_ms.is_nan() {
        f64::NAN
    } else {
        js::js_round(position_ms).max(0.0)
    };
    Some(SavedPlayback {
        v: 1,
        tracks: kept.iter().map(|item| item.track.clone()).collect(),
        cursor: queue.cursor - start,
        original: queue
            .original
            .iter()
            .filter_map(|uid| index.get(uid.as_str()).copied())
            .collect(),
        shuffle: queue.shuffle,
        repeat: queue.repeat,
        context_id: queue.context_id.clone(),
        position_ms: rounded.is_finite().then_some(rounded as i64),
    })
}

/// `isTrack` : un objet avec une clé, un titre et des artistes.
fn as_track(value: &Value) -> Option<Track> {
    let map = value.as_object()?;
    let shaped = js::text(map.get("key")).is_some()
        && js::text(map.get("title")).is_some()
        && map.get("artists").is_some_and(Value::is_array);
    shaped.then(|| Track(map.clone()))
}

/// Une session refaite : la file, et où reprendre le titre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct RevivedPlayback {
    pub queue: QueueState,
    #[ts(type = "number")]
    pub position_ms: Value,
}

/// La file refaite (entrées neuves, jamais un `uid` d'une autre exécution) ;
/// `None` si la sauvegarde est illisible.
pub fn revive_playback(saved: &Value, uids: &mut QueueUids) -> Option<RevivedPlayback> {
    let fields = saved.as_object()?;
    if fields.get("v").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let raw_tracks = fields.get("tracks")?.as_array()?;
    if raw_tracks.is_empty() {
        return None;
    }
    let tracks: Vec<Track> = raw_tracks.iter().map(as_track).collect::<Option<_>>()?;
    let cursor = js::integer(fields.get("cursor")).filter(|cursor| *cursor >= 0 && *cursor < tracks.len() as i64)?;
    let items: Vec<QueueItem> = tracks
        .into_iter()
        .map(|track| QueueItem {
            uid: uids.next_revived(),
            track: TrackRef::new(track),
            suggested: false,
        })
        .collect();
    // Les indices absents de `original` sont la FILE D'ATTENTE de l'utilisateur :
    // elle revient telle quelle. Une sauvegarde sans `original` lisible refait
    // un contexte entier.
    let mut indices: Vec<usize> = Vec::new();
    for raw in fields.get("original").and_then(Value::as_array).into_iter().flatten() {
        if let Some(index) = js::integer(Some(raw)).and_then(|i| usize::try_from(i).ok())
            && index < items.len()
            && !indices.contains(&index)
        {
            indices.push(index);
        }
    }
    let original: Vec<String> = if indices.is_empty() {
        items.iter().map(|item| item.uid.clone()).collect()
    } else {
        indices.iter().map(|index| items[*index].uid.clone()).collect()
    };
    let repeat = match js::text(fields.get("repeat")) {
        Some("all") => RepeatMode::All,
        Some("one") => RepeatMode::One,
        _ => RepeatMode::Off,
    };
    let position_ms = match fields.get("positionMs") {
        Some(Value::Number(number)) if number.as_f64().is_some_and(|n| n > 0.0) => Value::Number(number.clone()),
        _ => Value::from(0),
    };
    Some(RevivedPlayback {
        queue: QueueState {
            items,
            original,
            cursor,
            shuffle: fields.get("shuffle") == Some(&Value::Bool(true)),
            repeat,
            context_id: js::text(fields.get("contextId")).map(str::to_owned),
        },
        position_ms,
    })
}

/// Où poser le titre repris (`restorePlayback`) : au début s'il était fini.
pub fn restored_position(revived: &RevivedPlayback) -> Value {
    let duration = revived
        .queue
        .at_cursor_track()
        .and_then(|track| track.field("durationMs"))
        .and_then(Value::as_f64);
    let position = revived.position_ms.as_f64().unwrap_or(0.0);
    match duration {
        Some(duration) if position >= duration => Value::from(0),
        _ => revived.position_ms.clone(),
    }
}

#[cfg(test)]
mod tests;

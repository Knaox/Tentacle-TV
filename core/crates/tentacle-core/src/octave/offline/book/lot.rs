//! LE LOT des titres en route : ce qui a été demandé depuis le plus ancien titre encore en route, et ce qui l'a été dans la foulée
//! juste avant (moins de `LOT_GAP_MS` d'écart de proche en proche) : « 12 sur 30 », jamais « 512 sur 530 » parce qu'on a gardé
//! une discothèque hier. La taille d'un titre qu'on ne connaît pas encore est ESTIMÉE d'après les autres, et la file le dit. PUR.

use crate::octave::offline::kept::{KeptMusicTrack, track_stage};

const LOT_GAP_MS: i64 = 60_000;

/// Part de lui-même : en file, en route, ou arrêté par le système.
pub(super) fn moving(copy: &KeptMusicTrack) -> bool {
    matches!(copy.status.as_str(), "queued" | "downloading") || (copy.status == "paused" && !copy.paused_by_user)
}

pub(super) fn wanted_pause(copy: &KeptMusicTrack) -> bool {
    copy.status == "paused" && copy.paused_by_user
}

/// L'ordre où la file se lit : ce qui arrive, se prépare, attend, en pause, en défaut.
fn rank(copy: &KeptMusicTrack) -> usize {
    match track_stage(Some(copy)) {
        _ if wanted_pause(copy) => 3,
        "transferring" => 0,
        "preparing" => 1,
        "failed" => 4,
        _ => 2,
    }
}

/// Le lot, compté. PUR.
#[derive(Debug, PartialEq)]
pub(super) struct Lot<'a> {
    pub done: usize,
    pub total: usize,
    pub bytes_done: i64,
    pub bytes_total: Option<f64>,
    pub fraction: f64,
    pub estimated: bool,
    /// Ce qui doit encore arriver de lui-même.
    pub remaining: f64,
    pub server_pacing: bool,
    pub queue: Vec<&'a KeptMusicTrack>,
}

#[allow(clippy::cast_precision_loss)]
pub(super) fn lot_of(tracks: &[KeptMusicTrack]) -> Option<Lot<'_>> {
    let live: Vec<&KeptMusicTrack> = tracks.iter().filter(|copy| copy.status != "canceled").collect();
    let mut queue: Vec<&KeptMusicTrack> = live.iter().copied().filter(|copy| copy.status != "complete").collect();
    let oldest = queue.iter().map(|copy| copy.created_at).min()?;
    // En remontant tant que les demandes se suivent.
    let mut before: Vec<i64> = live
        .iter()
        .map(|copy| copy.created_at)
        .filter(|at| *at < oldest)
        .collect();
    before.sort_unstable_by(|a, b| b.cmp(a));
    let mut since = oldest;
    for at in before {
        if since - at > LOT_GAP_MS {
            break;
        }
        since = at;
    }
    let batch: Vec<&KeptMusicTrack> = live.into_iter().filter(|copy| copy.created_at >= since).collect();
    let size = |copy: &KeptMusicTrack| match copy.status.as_str() {
        "complete" => Some(copy.bytes_done as f64),
        _ => copy.expected_size.filter(|size| *size > 0).map(|size| size as f64),
    };
    let known: Vec<f64> = batch.iter().filter_map(|copy| size(copy)).collect();
    let mean = (!known.is_empty()).then(|| known.iter().sum::<f64>() / known.len() as f64);
    let sized = |copy: &KeptMusicTrack| size(copy).or(mean).unwrap_or(0.0);
    let bytes_total = mean.map(|_| batch.iter().map(|copy| sized(copy)).sum::<f64>());
    let bytes_done: i64 = batch.iter().map(|copy| copy.bytes_done).sum();
    let done = batch.iter().filter(|copy| copy.status == "complete").count();
    let left = |copy: &&&KeptMusicTrack| (sized(copy) - copy.bytes_done as f64).max(0.0);
    let stages: Vec<&str> = queue.iter().map(|copy| track_stage(Some(copy))).collect();
    queue.sort_by_key(|copy| (rank(copy), copy.created_at, copy.file_id));
    Some(Lot {
        done,
        total: batch.len(),
        bytes_done,
        bytes_total,
        fraction: match bytes_total.filter(|total| *total > 0.0) {
            Some(total) => (bytes_done as f64 / total).min(1.0),
            None => done as f64 / batch.len() as f64,
        },
        estimated: mean.is_some() && known.len() < batch.len(),
        remaining: batch.iter().filter(|copy| moving(copy)).map(|copy| left(&copy)).sum(),
        server_pacing: !stages.contains(&"transferring") && stages.contains(&"preparing"),
        queue,
    })
}

#[cfg(test)]
#[path = "lot_tests.rs"]
mod tests;

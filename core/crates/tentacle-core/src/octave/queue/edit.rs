//! Retirer, prolonger, remplacer — la fin de `octave/queueModel.ts`.

use std::collections::HashSet;

use serde_json::{Map, Value};

use super::entries::{QueueUids, wrap_tracks};
use super::{QueueItem, QueueState};
use crate::octave::track::{Track, TrackRef};

/// Retire une entrée à venir (le courant ne se retire pas : on passe au suivant).
pub fn remove_item(q: &QueueState, uid: &str) -> Option<QueueState> {
    let index = q.items.iter().position(|item| item.uid == uid)? as i64;
    if index == q.cursor {
        return None;
    }
    Some(QueueState {
        items: q.items.iter().filter(|item| item.uid != uid).cloned().collect(),
        original: q.original.iter().filter(|known| *known != uid).cloned().collect(),
        cursor: if index < q.cursor { q.cursor - 1 } else { q.cursor },
        ..q.clone()
    })
}

/// La radio SANS FIN : les titres d'une page suivante s'ajoutent au BOUT de la
/// file, sans ceux qu'elle porte déjà. Sans effet si la file n'est plus celle
/// de cette radio (`context_id`).
pub fn extend_with(q: &QueueState, context_id: &str, tracks: &[TrackRef], uids: &mut QueueUids) -> Option<QueueState> {
    if q.cursor < 0 || q.context_id.as_deref() != Some(context_id) {
        return None;
    }
    let mut known: HashSet<String> = q.items.iter().map(|item| item.track.key().to_owned()).collect();
    let fresh: Vec<TrackRef> = tracks
        .iter()
        .filter(|track| known.insert(track.key().to_owned()))
        .cloned()
        .collect();
    if fresh.is_empty() {
        return None;
    }
    let added = wrap_tracks(&fresh, uids);
    let mut next = q.clone();
    next.original.extend(added.iter().map(|item| item.uid.clone()));
    next.items.extend(added);
    Some(next)
}

/// Un titre a changé de nature (en attente → bibliothèque) : toutes ses
/// entrées prennent le nouveau titre, à la même place.
pub fn replace_track(q: &QueueState, matches: impl Fn(&Track) -> bool, next: &TrackRef) -> Option<QueueState> {
    map_tracks(q, |track| matches(track).then(|| next.clone()))
}

/// Patch d'un champ d'un titre partout dans la file (favori, disponibilité).
pub fn patch_tracks(q: &QueueState, key: &str, patch: &Map<String, Value>) -> Option<QueueState> {
    replace_tracks(q, key, |track| Some(TrackRef::new(track.with(patch.clone()))))
}

/// Chaque entrée du titre `key` passée par `update` ; un `update` qui rend
/// `None` (le même titre) ne change rien.
pub fn replace_tracks(q: &QueueState, key: &str, update: impl Fn(&TrackRef) -> Option<TrackRef>) -> Option<QueueState> {
    map_tracks(q, |track| if track.key() == key { update(track) } else { None })
}

fn map_tracks(q: &QueueState, update: impl Fn(&TrackRef) -> Option<TrackRef>) -> Option<QueueState> {
    let mut changed = false;
    let items: Vec<QueueItem> = q
        .items
        .iter()
        .map(|item| match update(&item.track) {
            Some(track) => {
                changed = true;
                QueueItem {
                    uid: item.uid.clone(),
                    track,
                    suggested: item.suggested,
                }
            }
            None => item.clone(),
        })
        .collect();
    changed.then(|| QueueState { items, ..q.clone() })
}

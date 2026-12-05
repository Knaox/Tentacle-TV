//! La QUEUE de la file : les suggestions de la lecture continue, et leurs LOTS (S1205) — PUR.
//!
//! Une suggestion de la lecture continue vit au BOUT de la suite du contexte, à part : jamais battue par
//! l'aléatoire, jamais rejouée par « Tout répéter », rangée sous sa rubrique. Une suggestion d'Enrichir (M-18)
//! est AUTRE CHOSE : intercalée dans la playlist affichée, elle porte `enrichSuggestionId` et suit la playlist.
//!
//! Un LOT : les titres d'une même arrivée (cinq, moins si le serveur en rend moins). La page d'une playlist
//! montre un lot à la fois — celui où est la lecture, sinon le premier encore à lire.

use std::collections::HashSet;

use super::enrich::SUGGESTION_FIELD;
use crate::octave::queue::{QueueItem, QueueState};
use crate::octave::track::TrackRef;

/// Une suggestion de la LECTURE CONTINUE (pas une suggestion d'Enrichir, qui fait partie de la playlist affichée).
pub fn is_continued(item: &QueueItem) -> bool {
    item.suggested && item.track.field(SUGGESTION_FIELD).is_none()
}

/// La playlist d'où vient la file en cours (`playlist:<id>`), si elle en vient.
pub fn playlist_of(q: &QueueState) -> Option<&str> {
    if q.cursor < 0 {
        return None;
    }
    q.context_id
        .as_deref()
        .and_then(|context| context.strip_prefix("playlist:"))
        .filter(|id| !id.is_empty())
}

/// La file sans ses suggestions de lecture continue ENCORE À LIRE (répétition allumée, réglage coupé) ;
/// `None` : elle n'en a pas.
pub fn without_upcoming(q: &QueueState) -> Option<QueueState> {
    let gone: HashSet<&str> = q
        .after_cursor()
        .iter()
        .filter(|item| is_continued(item))
        .map(|item| item.uid.as_str())
        .collect();
    if gone.is_empty() {
        return None;
    }
    Some(QueueState {
        items: q
            .items
            .iter()
            .filter(|item| !gone.contains(item.uid.as_str()))
            .cloned()
            .collect(),
        original: q
            .original
            .iter()
            .filter(|uid| !gone.contains(uid.as_str()))
            .cloned()
            .collect(),
        ..q.clone()
    })
}

/// Les lots de la file, dans l'ordre : chaque arrivée connue (`lots`, par `uid`) avec ses entrées encore dans la
/// file et leur place ; les suggestions qu'aucune arrivée ne connaît ferment la marche, ensemble.
fn lots_in<'a>(q: &'a QueueState, lots: &[Vec<String>]) -> Vec<Vec<(usize, &'a QueueItem)>> {
    let mut groups: Vec<Vec<(usize, &QueueItem)>> = vec![Vec::new(); lots.len() + 1];
    for (at, item) in q.items.iter().enumerate().filter(|(_, item)| is_continued(item)) {
        let lot = lots
            .iter()
            .position(|lot| lot.contains(&item.uid))
            .unwrap_or(lots.len());
        groups[lot].push((at, item));
    }
    groups.retain(|group| !group.is_empty());
    groups
}

/// Le lot que MONTRE la page de la playlist de cette file : celui où est la lecture ; sinon le premier qui a
/// encore un titre à lire. Vide : la file n'a pas de suggestion à montrer.
pub fn shown_lot<'a>(q: &'a QueueState, lots: &[Vec<String>]) -> Vec<&'a QueueItem> {
    let groups = lots_in(q, lots);
    let cursor = q.cursor;
    let holds = |group: &Vec<(usize, &QueueItem)>, wanted: fn(i64, i64) -> bool| {
        group.iter().any(|(at, _)| wanted(*at as i64, cursor))
    };
    let pick = groups
        .iter()
        .position(|group| holds(group, |at, cursor| at == cursor))
        .or_else(|| groups.iter().position(|group| holds(group, |at, cursor| at > cursor)));
    pick.map(|at| groups[at].iter().map(|(_, item)| *item).collect())
        .unwrap_or_default()
}

/// Les `uid` du lot qui vient d'arriver (les `added` dernières entrées), rangés après les lots encore dans la file.
pub fn record_lot(q: &QueueState, lots: &mut Vec<Vec<String>>, added: usize) {
    let known: HashSet<&str> = q.items.iter().map(|item| item.uid.as_str()).collect();
    lots.retain(|lot| lot.iter().any(|uid| known.contains(uid.as_str())));
    if added == 0 {
        return;
    }
    let from = q.items.len().saturating_sub(added);
    lots.push(q.items[from..].iter().map(|item| item.uid.clone()).collect());
}

/// Les titres d'un lot, dans son ordre.
pub fn tracks_of(lot: &[&QueueItem]) -> Vec<TrackRef> {
    lot.iter().map(|item| item.track.clone()).collect()
}

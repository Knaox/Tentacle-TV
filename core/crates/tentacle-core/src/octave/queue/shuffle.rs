//! L'ALÉATOIRE d'une file en cours — `setShuffle` de `octave/queueFiles.ts`.

use std::collections::HashMap;

use super::entries::{Random, shuffled};
use super::files::{context_set, rebuild, split};
use super::{QueueItem, QueueState};
use crate::octave::continuation::tail::is_continued;
use crate::octave::js::slice_bounds;

/// Aléatoire : allumé, seule la suite du contexte est battue (sans les suggestions de la lecture continue) ; éteint, le
/// contexte reprend son ordre au titre en cours (ou au dernier titre du
/// contexte lu avant lui), la file d'attente toujours devant.
pub fn set_shuffle(q: &QueueState, on: bool, random: Random<'_>) -> Option<QueueState> {
    if on == q.shuffle {
        return None;
    }
    let Some(current) = q.at_cursor().cloned() else {
        return Some(QueueState {
            shuffle: on,
            ..q.clone()
        });
    };
    if on {
        let (user, context) = split(q);
        // Les suggestions de la lecture continue restent APRÈS la playlist, dans leur ordre : jamais battues.
        let (tail, own): (Vec<QueueItem>, Vec<QueueItem>) = context.into_iter().partition(is_continued);
        let mut context = shuffled(&own, random);
        context.extend(tail);
        return Some(QueueState {
            shuffle: true,
            ..rebuild(q, user, context)
        });
    }
    let ctx = context_set(q);
    let by_uid: HashMap<&str, &QueueItem> = q.items.iter().map(|item| (item.uid.as_str(), item)).collect();
    let ordered: Vec<QueueItem> = q
        .original
        .iter()
        .filter_map(|uid| by_uid.get(uid.as_str()).map(|item| (*item).clone()))
        .collect();
    let played = q.head().split_last().map_or(&[][..], |(_, before)| before);
    let current_in_context = ctx.contains(current.uid.as_str());
    // L'ancre : le courant s'il est du contexte, sinon le dernier titre du contexte déjà lu.
    let anchor_uid = if current_in_context {
        Some(current.uid.as_str())
    } else {
        played
            .iter()
            .rev()
            .find(|item| ctx.contains(item.uid.as_str()))
            .map(|item| item.uid.as_str())
    };
    let anchor: i64 = anchor_uid
        .and_then(|uid| ordered.iter().position(|item| item.uid == uid))
        .map_or(-1, |index| index as i64);
    let (head_from, head_to) = slice_bounds(ordered.len(), 0, if current_in_context { anchor } else { anchor + 1 });
    let played_user: Vec<QueueItem> = played
        .iter()
        .filter(|item| !ctx.contains(item.uid.as_str()))
        .cloned()
        .collect();
    let (user, _) = split(q);
    let cursor = (head_to - head_from + played_user.len()) as i64;
    let mut items = ordered[head_from..head_to].to_vec();
    items.extend(played_user);
    items.push(current);
    items.extend(user);
    let (tail_from, tail_to) = slice_bounds(ordered.len(), anchor + 1, ordered.len() as i64);
    items.extend_from_slice(&ordered[tail_from..tail_to]);
    Some(QueueState {
        shuffle: false,
        items,
        cursor,
        ..q.clone()
    })
}

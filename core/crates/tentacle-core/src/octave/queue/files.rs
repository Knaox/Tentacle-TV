//! Les DEUX FILES — `octave/queueFiles.ts` : la file d'attente de
//! l'utilisateur et la file du contexte (l'album, la playlist, la radio).
//!
//! Après le titre en cours vient TOUJOURS la file d'attente, puis la suite du
//! contexte. « Lire ensuite » : en TÊTE de la file d'attente ; « Ajouter à la
//! file d'attente » : à son BOUT. Un nouveau contexte GARDE la file d'attente.
//! L'aléatoire ne bat que la suite du contexte. Une entrée ne se déplace que
//! dans SA file. « Tout répéter » reboucle sur le contexte seul.

use std::collections::HashSet;

use super::entries::{QueueUids, wrap_tracks};
use super::{QueueItem, QueueState};
use crate::octave::continuation::tail::is_continued;
use crate::octave::track::TrackRef;

/// Ce qui reste à lire, rangé en deux files.
#[derive(Clone, Debug, PartialEq)]
pub struct QueueSections {
    pub current: Option<QueueItem>,
    /// La file d'attente de l'utilisateur, dans l'ordre où elle se lira.
    pub user_queue: Vec<QueueItem>,
    /// La suite du contexte, après la file d'attente.
    pub context_queue: Vec<QueueItem>,
}

pub(super) fn context_set(q: &QueueState) -> HashSet<&str> {
    q.original.iter().map(String::as_str).collect()
}

/// Vrai pour une entrée mise par l'utilisateur.
pub fn is_user_entry(q: &QueueState, uid: &str) -> bool {
    q.items.iter().any(|item| item.uid == uid) && !q.original.iter().any(|known| known == uid)
}

pub(super) fn split(q: &QueueState) -> (Vec<QueueItem>, Vec<QueueItem>) {
    let ctx = context_set(q);
    q.after_cursor()
        .iter()
        .cloned()
        .partition(|item| !ctx.contains(item.uid.as_str()))
}

pub fn queue_sections(q: &QueueState) -> QueueSections {
    let (user_queue, context_queue) = split(q);
    QueueSections {
        current: q.at_cursor().cloned(),
        user_queue,
        context_queue,
    }
}

/// La suite refaite : l'historique et le courant, puis la file d'attente, puis le contexte.
pub(super) fn rebuild(q: &QueueState, user: Vec<QueueItem>, context: Vec<QueueItem>) -> QueueState {
    let mut items = q.head().to_vec();
    items.extend(user);
    items.extend(context);
    QueueState { items, ..q.clone() }
}

/// Remet la file d'attente devant la suite du contexte ; `None` : elle y est déjà.
pub fn user_queue_first(q: &QueueState) -> Option<QueueState> {
    if q.cursor < 0 {
        return None;
    }
    let (user, context) = split(q);
    let after = q.after_cursor();
    let same = user
        .iter()
        .enumerate()
        .all(|(index, item)| after.get(index).is_some_and(|placed| placed.uid == item.uid));
    (!same).then(|| rebuild(q, user, context))
}

/// Une file sans courant : les titres deviennent le contexte, le premier se lit.
fn fresh(q: &QueueState, added: Vec<QueueItem>) -> QueueState {
    QueueState {
        original: added.iter().map(|item| item.uid.clone()).collect(),
        cursor: if added.is_empty() { -1 } else { 0 },
        items: added,
        ..q.clone()
    }
}

/// « Lire ensuite » : en tête de la file d'attente (les titres d'un même geste gardent leur ordre).
pub fn play_next(q: &QueueState, tracks: &[TrackRef], uids: &mut QueueUids) -> Option<QueueState> {
    let added = wrap_tracks(tracks, uids);
    if q.cursor < 0 {
        return Some(fresh(q, added));
    }
    if added.is_empty() {
        return None;
    }
    let (user, context) = split(q);
    let mut queue = added;
    queue.extend(user);
    Some(rebuild(q, queue, context))
}

/// « Ajouter à la file d'attente » : au bout de la file d'attente, avant la suite du contexte.
pub fn enqueue(q: &QueueState, tracks: &[TrackRef], uids: &mut QueueUids) -> Option<QueueState> {
    let added = wrap_tracks(tracks, uids);
    if q.cursor < 0 {
        return Some(fresh(q, added));
    }
    if added.is_empty() {
        return None;
    }
    let (mut user, context) = split(q);
    user.extend(added);
    Some(rebuild(q, user, context))
}

/// « Effacer la file d'attente » : la suite du contexte reprend juste après le courant.
pub fn clear_user_queue(q: &QueueState) -> Option<QueueState> {
    let (user, context) = split(q);
    (!user.is_empty()).then(|| rebuild(q, Vec::new(), context))
}

/// Un nouveau contexte lancé (`next`, né de `create_queue`) : la file d'attente
/// encore à lire de `prev` passe juste après son titre, avant sa suite.
pub fn carry_user_queue(prev: &QueueState, next: QueueState) -> QueueState {
    let (user, _) = split(prev);
    if user.is_empty() || next.cursor < 0 {
        return next;
    }
    let (_, context) = split(&next);
    rebuild(&next, user, context)
}

/// Déplace une entrée à venir à la place `to_index` de SA file.
pub fn move_upcoming(q: &QueueState, uid: &str, to_index: i64) -> Option<QueueState> {
    let (mut user, context) = split(q);
    // Trois files : celle de l'utilisateur, la suite du contexte, les suggestions de la lecture continue au bout
    // (S1205) — une entrée ne change jamais de file.
    let (mut suggested, mut context): (Vec<QueueItem>, Vec<QueueItem>) = context.into_iter().partition(is_continued);
    let list = [&mut user, &mut context, &mut suggested]
        .into_iter()
        .find(|list| list.iter().any(|item| item.uid == uid))?;
    let from = list.iter().position(|item| item.uid == uid)?;
    let target = to_index.max(0).min(list.len() as i64 - 1) as usize;
    if target == from {
        return None;
    }
    let moved = list.remove(from);
    list.insert(target, moved);
    context.extend(suggested);
    Some(rebuild(q, user, context))
}

/// Saute à une entrée (clic dans la file). Vers l'avant : les titres du
/// contexte passés deviennent l'historique, la file d'attente sautée reste à
/// lire juste après. Vers l'arrière : le titre revient, la file d'attente devant.
/// `None` : l'entrée n'est pas dans la file. Sauter au courant rend une file
/// NEUVE (le TypeScript relançait alors le titre).
pub fn jump_to(q: &QueueState, uid: &str) -> Option<QueueState> {
    let index = q.items.iter().position(|item| item.uid == uid)?;
    let position = index as i64;
    if position == q.cursor {
        return Some(q.clone());
    }
    if position < q.cursor {
        let back = QueueState {
            cursor: position,
            ..q.clone()
        };
        return Some(user_queue_first(&back).unwrap_or(back));
    }
    let ctx = context_set(q);
    let head_len = q.head().len();
    let (skipped_user, skipped_context): (Vec<QueueItem>, Vec<QueueItem>) = q.items[head_len.min(index)..index]
        .iter()
        .cloned()
        .partition(|item| !ctx.contains(item.uid.as_str()));
    let mut items = q.head().to_vec();
    items.extend(skipped_context);
    let cursor = items.len() as i64;
    items.push(q.items[index].clone());
    items.extend(skipped_user);
    items.extend_from_slice(&q.items[index + 1..]);
    let jumped = QueueState {
        items,
        cursor,
        ..q.clone()
    };
    Some(user_queue_first(&jumped).unwrap_or(jumped))
}

/// La SUITE d'un titre (la radio d'un clic de recherche) : la suite du contexte
/// est remplacée par `tracks` (le titre lui-même écarté), la file d'attente
/// reste devant, la file prend le contexte `context_id`. Sans effet si `uid`
/// n'est plus le courant.
pub fn follow_with(
    q: &QueueState,
    uid: &str,
    tracks: &[TrackRef],
    context_id: &str,
    uids: &mut QueueUids,
) -> Option<QueueState> {
    let current = q.at_cursor().filter(|item| item.uid == uid)?;
    let others: Vec<TrackRef> = tracks
        .iter()
        .filter(|track| track.key() != current.track.key())
        .cloned()
        .collect();
    let added = wrap_tracks(&others, uids);
    if added.is_empty() {
        return None;
    }
    let ctx = context_set(q);
    let head = q.head();
    let (user, _) = split(q);
    let original: Vec<String> = head
        .iter()
        .filter(|item| ctx.contains(item.uid.as_str()))
        .chain(added.iter())
        .map(|item| item.uid.clone())
        .collect();
    let mut items = head.to_vec();
    items.extend(user);
    items.extend(added);
    Some(QueueState {
        items,
        original,
        context_id: Some(context_id.to_owned()),
        ..q.clone()
    })
}

/// « Tout répéter » au bout de la file : on reboucle sur le CONTEXTE seul. Une
/// file faite de la seule file d'attente reboucle entière.
pub fn wrap_to_start(q: &QueueState) -> QueueState {
    let ctx = context_set(q);
    let of_context = |with_continued: bool| -> Vec<QueueItem> {
        q.items
            .iter()
            .filter(|item| ctx.contains(item.uid.as_str()) && (with_continued || !is_continued(item)))
            .cloned()
            .collect()
    };
    // Les suggestions de la lecture continue ne sont pas le contexte : on reboucle sans elles (S1205).
    let mut items = of_context(false);
    if items.is_empty() {
        items = of_context(true);
    }
    if items.is_empty() {
        return QueueState { cursor: 0, ..q.clone() };
    }
    QueueState {
        items,
        cursor: 0,
        ..q.clone()
    }
}

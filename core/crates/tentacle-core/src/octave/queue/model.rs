//! Naître, avancer, revenir — `octave/queueModel.ts`.
//!
//! Un titre INDISPONIBLE reste dans la file, grisé, mais n'y est jamais lu :
//! départ, fin du titre, « Suivant », « Précédent » passent par-dessus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entries::{QueueUids, Random, shuffled, wrap_tracks};
use super::files::{user_queue_first, wrap_to_start};
use super::{QueueItem, QueueState, RepeatMode};
use crate::octave::playability::{PlayabilityBook, is_track_unavailable};
use crate::octave::track::TrackRef;

/// Au-delà, « Précédent » revient au début du titre au lieu de changer de titre.
pub const RESTART_THRESHOLD_MS: f64 = 3_000.0;

fn playable(item: Option<&QueueItem>, book: &PlayabilityBook) -> bool {
    item.is_some_and(|item| !is_track_unavailable(&item.track, book))
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct CreateQueueOptions {
    #[ts(optional)]
    pub shuffle: Option<bool>,
    #[ts(optional)]
    pub repeat: Option<RepeatMode>,
    #[ts(optional)]
    pub context_id: Option<String>,
}

/// Une file née d'une liste, lue à partir de `start_index` (en aléatoire : ce titre d'abord).
pub fn create_queue(
    tracks: &[TrackRef],
    start_index: i64,
    options: &CreateQueueOptions,
    random: Random<'_>,
    uids: &mut QueueUids,
    book: &PlayabilityBook,
) -> QueueState {
    let shuffle = options.shuffle.unwrap_or(false);
    let repeat = options.repeat.unwrap_or_default();
    if tracks.is_empty() {
        return QueueState {
            repeat,
            shuffle,
            ..QueueState::empty()
        };
    }
    let items = wrap_tracks(tracks, uids);
    let clamped = start_index.max(0).min(tracks.len() as i64 - 1) as usize;
    let start = first_playable_from(&items, clamped, book);
    let original: Vec<String> = items.iter().map(|item| item.uid.clone()).collect();
    let context_id = options.context_id.clone();
    if !shuffle {
        return QueueState {
            items,
            original,
            cursor: start as i64,
            shuffle,
            repeat,
            context_id,
        };
    }
    let first = items[start].clone();
    let others: Vec<QueueItem> = items
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != start)
        .map(|(_, item)| item.clone())
        .collect();
    let mut shuffled_items = vec![first];
    shuffled_items.extend(shuffled(&others, random));
    QueueState {
        items: shuffled_items,
        original,
        cursor: 0,
        shuffle,
        repeat,
        context_id,
    }
}

/// Le premier titre lisible à partir de `start` (puis depuis le début) ; aucun : `start`, tel quel.
fn first_playable_from(items: &[QueueItem], start: usize, book: &PlayabilityBook) -> usize {
    (0..items.len())
        .map(|step| (start + step) % items.len())
        .find(|index| playable(items.get(*index), book))
        .unwrap_or(start)
}

pub fn current_item(q: &QueueState) -> Option<&QueueItem> {
    q.at_cursor()
}

/// Ce que rend `advance` quand il y a une suite : la MÊME file (la répétition
/// d'un titre le rejoue) ou une file avancée.
#[derive(Clone, Debug, PartialEq)]
pub enum Advanced {
    Same,
    Moved(QueueState),
}

/// L'entrée qui suit. `auto` : la fin naturelle du titre — la répétition d'un
/// titre le rejoue. Un geste (« Suivant ») passe toujours au titre d'après.
pub fn peek_next(q: &QueueState, auto: bool, book: &PlayabilityBook) -> Option<QueueItem> {
    match advance(q, auto, book)? {
        Advanced::Same => current_item(q).cloned(),
        Advanced::Moved(moved) => current_item(&moved).cloned(),
    }
}

/// Avance jusqu'à la prochaine entrée LISIBLE ; `None` à la fin de la file.
pub fn advance(q: &QueueState, auto: bool, book: &PlayabilityBook) -> Option<Advanced> {
    if q.cursor < 0 {
        return None;
    }
    if auto && q.repeat == RepeatMode::One && playable(current_item(q), book) {
        return Some(Advanced::Same);
    }
    let mut state = step_forward(q)?;
    // Au plus un tour complet (et le rebouclage) : une file sans rien de lisible s'arrête.
    for _ in 0..=q.items.len() {
        if playable(current_item(&state), book) {
            return Some(Advanced::Moved(state));
        }
        state = step_forward(&state)?;
    }
    None
}

fn step_forward(q: &QueueState) -> Option<QueueState> {
    if q.cursor + 1 < q.items.len() as i64 {
        return Some(QueueState {
            cursor: q.cursor + 1,
            ..q.clone()
        });
    }
    (q.repeat != RepeatMode::Off).then(|| wrap_to_start(q))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum PreviousOutcome {
    Restart,
    Moved { queue: QueueState },
}

/// « Précédent » : au début du titre s'il a déjà joué, sinon le titre d'avant.
pub fn previous(q: &QueueState, position_ms: f64, book: &PlayabilityBook) -> PreviousOutcome {
    if q.cursor < 0 || position_ms > RESTART_THRESHOLD_MS {
        return PreviousOutcome::Restart;
    }
    // Le titre lisible d'avant ; la file d'attente reste devant : revenu en
    // arrière, elle se lit encore avant la suite du contexte.
    if let Some(before) = last_playable(&q.items, q.cursor - 1, 0, book) {
        let back = QueueState {
            cursor: before,
            ..q.clone()
        };
        let queue = user_queue_first(&back).unwrap_or(back);
        return PreviousOutcome::Moved { queue };
    }
    if q.repeat == RepeatMode::All
        && let Some(last) = last_playable(&q.items, q.items.len() as i64 - 1, q.cursor + 1, book)
    {
        return PreviousOutcome::Moved {
            queue: QueueState {
                cursor: last,
                ..q.clone()
            },
        };
    }
    PreviousOutcome::Restart
}

fn last_playable(items: &[QueueItem], from: i64, to: i64, book: &PlayabilityBook) -> Option<i64> {
    let mut index = from;
    while index >= to {
        if playable(usize::try_from(index).ok().and_then(|i| items.get(i)), book) {
            return Some(index);
        }
        index -= 1;
    }
    None
}

/// Ce qui reste à lire, dans l'ordre (sans le courant).
pub fn upcoming(q: &QueueState) -> &[QueueItem] {
    q.after_cursor()
}

/// Ce qui a déjà été lu, dans l'ordre.
pub fn history(q: &QueueState) -> &[QueueItem] {
    if q.cursor < 0 {
        return &[];
    }
    let end = usize::try_from(q.cursor).unwrap_or(0).min(q.items.len());
    &q.items[..end]
}

pub fn cycle_repeat(mode: RepeatMode) -> RepeatMode {
    match mode {
        RepeatMode::Off => RepeatMode::All,
        RepeatMode::All => RepeatMode::One,
        RepeatMode::One => RepeatMode::Off,
    }
}

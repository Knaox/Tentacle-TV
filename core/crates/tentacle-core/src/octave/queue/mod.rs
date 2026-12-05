//! La FILE de lecture d'Octave, pure — `octave/queueModel.ts`,
//! `octave/queueFiles.ts`, `octave/queueEntries.ts`, à l'identique.
//!
//! Le moteur ne connaît que le titre courant et le suivant ; l'ordre,
//! l'aléatoire et la répétition vivent ICI. Chaque entrée a un `uid` à elle :
//! un même titre peut figurer deux fois dans la file. `items` est l'ordre de
//! LECTURE ; `original` garde l'ordre du contexte (album, playlist). Une entrée
//! absente de `original` est de la FILE D'ATTENTE de l'utilisateur.
//!
//! Là où le TypeScript rendait « la même file » (le même objet), les règles
//! rendent `None` : l'appelant sait qu'il n'y a rien à redire au moteur.

mod context;
mod edit;
mod entries;
mod files;
mod model;
mod run;
mod shuffle;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::track::TrackRef;

pub use context::{queue_context_kind, queue_context_title_key};
pub use edit::{extend_with, patch_tracks, remove_item, replace_track, replace_tracks};
pub use entries::{QueueUids, Random, shuffled, wrap_tracks};
pub use files::{
    QueueSections, carry_user_queue, clear_user_queue, enqueue, follow_with, is_user_entry, jump_to, move_upcoming,
    play_next, queue_sections, user_queue_first, wrap_to_start,
};
pub use model::{
    Advanced, CreateQueueOptions, PreviousOutcome, RESTART_THRESHOLD_MS, advance, create_queue, current_item,
    cycle_repeat, history, peek_next, previous, upcoming,
};
pub use run::{QueueGesture, QueueOutcome, QueueRunner, QueueStep, apply_gesture};
pub use shuffle::set_shuffle;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct QueueItem {
    pub uid: String,
    #[ts(type = "Record<string, unknown>")]
    pub track: TrackRef,
    /// Un titre SUGGÉRÉ par la lecture continue (M-17, vague 4M) : marqué dans la file, jamais gardé hors ligne,
    /// jamais écrit dans une playlist. Absent du JSON quand il est faux : la forme d'avant ne bouge pas.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suggested: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueState {
    pub items: Vec<QueueItem>,
    /// Les `uid` dans l'ordre du contexte (hors aléatoire).
    pub original: Vec<String>,
    /// L'entrée courante dans `items`, -1 pour une file vide.
    pub cursor: i64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    /// D'où vient la file (`album:<id>`, `playlist:<id>`, `liked`, `search`…).
    pub context_id: Option<String>,
}

impl Default for QueueState {
    fn default() -> Self {
        Self::empty()
    }
}

impl QueueState {
    /// `EMPTY_QUEUE`.
    pub fn empty() -> Self {
        Self {
            items: Vec::new(),
            original: Vec::new(),
            cursor: -1,
            shuffle: false,
            repeat: RepeatMode::Off,
            context_id: None,
        }
    }

    /// `q.items[q.cursor]`, hors bornes compris.
    pub(super) fn at_cursor(&self) -> Option<&QueueItem> {
        usize::try_from(self.cursor)
            .ok()
            .and_then(|index| self.items.get(index))
    }

    /// Le titre de l'entrée courante.
    pub(super) fn at_cursor_track(&self) -> Option<&TrackRef> {
        self.at_cursor().map(|item| &item.track)
    }

    /// `q.items.slice(0, q.cursor + 1)` : l'historique et le courant.
    pub(super) fn head(&self) -> &[QueueItem] {
        let end = usize::try_from(self.cursor + 1).unwrap_or(0).min(self.items.len());
        &self.items[..end]
    }

    /// `q.items.slice(q.cursor + 1)` — rien pour une file sans courant.
    pub(super) fn after_cursor(&self) -> &[QueueItem] {
        if self.cursor < 0 {
            return &[];
        }
        let start = usize::try_from(self.cursor + 1).unwrap_or(0).min(self.items.len());
        &self.items[start..]
    }
}

#[cfg(test)]
mod tests;

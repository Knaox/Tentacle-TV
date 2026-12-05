//! Les GESTES sur la file, nommés — ce que `octaveQueueActions.ts` et
//! `octavePlayer.ts` appliquaient à la file. Un geste entre, la file d'après
//! sort, avec ce que l'appelant doit en savoir : a-t-elle changé (sinon rien à
//! redire au moteur), et l'issue (« fin de file », « reprendre au début »…).
//!
//! C'est la forme sous laquelle la file traverse la porte, et celle des cas
//! de parité : la même suite de gestes, rejouée par le TypeScript et par ici.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::entries::{QueueUids, Random as Draw};
use super::model::{Advanced, CreateQueueOptions, PreviousOutcome, advance, create_queue, cycle_repeat, previous};
use super::{
    QueueState, carry_user_queue, clear_user_queue, enqueue, extend_with, follow_with, jump_to, move_upcoming,
    patch_tracks, play_next, remove_item, replace_track, replace_tracks, set_shuffle,
};
use crate::host::Random;
use crate::octave::playability::{PlayabilityBook, refused};
use crate::octave::track::TrackRef;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum QueueGesture {
    /// Fin du titre (`auto`) ou « Suivant ».
    Advance {
        auto: bool,
    },
    /// « Précédent », à cette position du titre en cours.
    Previous {
        position_ms: f64,
    },
    CycleRepeat,
    SetShuffle {
        on: bool,
    },
    /// « Lire ensuite ».
    PlayNext {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    /// « Ajouter à la file d'attente ».
    Enqueue {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    ClearUserQueue,
    Remove {
        uid: String,
    },
    /// `to_index` : la place dans SA file (file d'attente, ou suite du contexte).
    Move {
        uid: String,
        to_index: i64,
    },
    JumpTo {
        uid: String,
    },
    /// La suite du titre `uid` devient `tracks`, s'il est encore le courant.
    FollowWith {
        uid: String,
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        context_id: String,
    },
    /// La page suivante de la radio `context_id` au bout de la file.
    ExtendWith {
        context_id: String,
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    /// La lecture continue (M-17) : des titres SUGGÉRÉS au bout de la file, marqués, sans doublon.
    Continue {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    /// Un champ d'un titre, partout dans la file (favori, disponibilité).
    PatchTracks {
        key: String,
        #[ts(type = "Record<string, unknown>")]
        patch: Map<String, Value>,
    },
    /// Un titre a changé de nature : ses entrées prennent le nouveau titre.
    ReplaceTrack {
        key: String,
        #[ts(type = "Record<string, unknown>")]
        track: TrackRef,
    },
    /// La source a refusé ce titre : ses entrées sont marquées illisibles.
    Refuse {
        key: String,
        #[serde(default)]
        #[ts(optional)]
        reason: Option<String>,
    },
    /// Un nouveau contexte lancé (un album, une playlist) : la file d'attente
    /// encore à lire passe avant sa suite ; aléatoire et répétition restent.
    Launch {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        start_index: i64,
        #[serde(default)]
        #[ts(optional)]
        context_id: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum QueueOutcome {
    /// La file a changé.
    Changed,
    /// La même file : rien à redire au moteur.
    Unchanged,
    /// Le curseur est passé à une autre entrée (suivant, précédent).
    Moved,
    /// Fin du titre en « répéter ce titre » : le même titre se rejoue.
    Replay,
    /// Plus rien à lire après.
    End,
    /// « Précédent » revient au début du titre en cours.
    Restart,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QueueStep {
    /// La file d'après ; `None` : la même.
    pub queue: Option<QueueState>,
    pub outcome: QueueOutcome,
}

/// D'où viennent les tirages de l'aléatoire.
#[derive(Clone)]
enum Draws {
    /// Une suite donnée, relue en boucle (tests, parité).
    Scripted { values: Vec<f64>, next: usize },
    /// Le hasard de l'hôte (`context.random`) — le `Math.random` d'avant.
    Host(Random),
}

/// Ce qu'il faut pour appliquer des gestes : les compteurs d'`uid`, les états
/// de lisibilité appris, les tirages.
#[derive(Clone)]
pub struct QueueRunner {
    pub uids: QueueUids,
    pub book: PlayabilityBook,
    draws: Draws,
}

impl QueueRunner {
    pub fn with_random(uids: QueueUids, book: PlayabilityBook, random: Random) -> Self {
        Self {
            uids,
            book,
            draws: Draws::Host(random),
        }
    }

    pub fn scripted(uids: QueueUids, book: PlayabilityBook, values: Vec<f64>) -> Self {
        Self {
            uids,
            book,
            draws: Draws::Scripted { values, next: 0 },
        }
    }

    /// Une file née d'une liste (`createQueue`).
    pub fn create(&mut self, tracks: &[TrackRef], start_index: i64, options: &CreateQueueOptions) -> QueueState {
        let Self { uids, book, draws } = self;
        create_queue(tracks, start_index, options, &mut || draws.draw(), uids, book)
    }

    pub fn apply(&mut self, q: &QueueState, gesture: &QueueGesture) -> QueueStep {
        let Self { uids, book, draws } = self;
        apply_gesture(q, gesture, uids, book, &mut || draws.draw())
    }
}

/// Un geste sur une file : la file d'après (ou `None` : la même) et l'issue.
/// Les compteurs d'`uid`, les états appris et les tirages sont à l'appelant.
pub fn apply_gesture(
    q: &QueueState,
    gesture: &QueueGesture,
    uids: &mut QueueUids,
    book: &PlayabilityBook,
    random: Draw<'_>,
) -> QueueStep {
    let changed = |queue: Option<QueueState>| QueueStep {
        outcome: if queue.is_some() {
            QueueOutcome::Changed
        } else {
            QueueOutcome::Unchanged
        },
        queue,
    };
    match gesture {
        QueueGesture::Advance { auto } => match advance(q, *auto, book) {
            None => QueueStep {
                queue: None,
                outcome: QueueOutcome::End,
            },
            Some(Advanced::Same) => QueueStep {
                queue: None,
                outcome: QueueOutcome::Replay,
            },
            Some(Advanced::Moved(queue)) => QueueStep {
                queue: Some(queue),
                outcome: QueueOutcome::Moved,
            },
        },
        QueueGesture::Previous { position_ms } => match previous(q, *position_ms, book) {
            PreviousOutcome::Restart => QueueStep {
                queue: None,
                outcome: QueueOutcome::Restart,
            },
            PreviousOutcome::Moved { queue } => QueueStep {
                queue: Some(queue),
                outcome: QueueOutcome::Moved,
            },
        },
        QueueGesture::CycleRepeat => {
            let next = QueueState {
                repeat: cycle_repeat(q.repeat),
                ..q.clone()
            };
            // Répétition allumée : la lecture continue se tait, ses titres encore à lire quittent la file (S1205).
            let kept = Some(&next).filter(|next| next.repeat != super::RepeatMode::Off);
            let trimmed = kept.and_then(crate::octave::continuation::tail::without_upcoming);
            changed(Some(trimmed.unwrap_or(next)))
        }
        QueueGesture::SetShuffle { on } => changed(set_shuffle(q, *on, &mut *random)),
        QueueGesture::PlayNext { tracks } => changed(play_next(q, tracks, uids)),
        QueueGesture::Enqueue { tracks } => changed(enqueue(q, tracks, uids)),
        QueueGesture::ClearUserQueue => changed(clear_user_queue(q)),
        QueueGesture::Remove { uid } => changed(remove_item(q, uid)),
        QueueGesture::Move { uid, to_index } => changed(move_upcoming(q, uid, *to_index)),
        QueueGesture::JumpTo { uid } => changed(jump_to(q, uid)),
        QueueGesture::FollowWith {
            uid,
            tracks,
            context_id,
        } => changed(follow_with(q, uid, tracks, context_id, uids)),
        QueueGesture::ExtendWith { context_id, tracks } => changed(extend_with(q, context_id, tracks, uids)),
        QueueGesture::Continue { tracks } => changed(crate::octave::continuation::continue_with(q, tracks, uids)),
        QueueGesture::PatchTracks { key, patch } => changed(patch_tracks(q, key, patch)),
        QueueGesture::ReplaceTrack { key, track } => changed(replace_track(q, |known| known.key() == key, track)),
        QueueGesture::Refuse { key, reason } => {
            changed(replace_tracks(q, key, |track| refused(track, reason.as_deref())))
        }
        QueueGesture::Launch {
            tracks,
            start_index,
            context_id,
        } => {
            let options = CreateQueueOptions {
                shuffle: Some(q.shuffle),
                repeat: Some(q.repeat),
                context_id: context_id.clone(),
            };
            let next = create_queue(tracks, *start_index, &options, &mut *random, uids, book);
            changed(Some(carry_user_queue(q, next)))
        }
    }
}

impl Draws {
    fn draw(&mut self) -> f64 {
        match self {
            Self::Scripted { values, next } => {
                if values.is_empty() {
                    return 0.0;
                }
                let value = values[*next % values.len()];
                *next += 1;
                value
            }
            Self::Host(random) => random.unit(),
        }
    }
}

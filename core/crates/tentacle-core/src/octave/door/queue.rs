//! La file, la lisibilité et la reprise, telles qu'elles traversent la porte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::Unknown;
use crate::door::Refusal;
use crate::host::Random;
use crate::octave::playability::{
    PlayabilityBook, PlayabilityPatch, TrackPlayability, UnplayableActionsInput, UnplayableNotice,
    is_track_unavailable, track_playability, unplayable_notice,
};
use crate::octave::queue::{
    CreateQueueOptions, QueueGesture, QueueOutcome, QueueRunner, QueueState, QueueUids, current_item, peek_next,
    queue_context_kind, queue_context_title_key, queue_sections,
};
use crate::octave::resume::{
    RESUME_MAX_TRACKS, RevivedPlayback, SavedPlayback, restored_position, revive_playback, save_playback,
};
use crate::octave::track::TrackRef;

/// Un état de lisibilité appris pour un titre (`announcePlayability`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct QueueLearned {
    pub key: String,
    #[serde(flatten)]
    pub patch: PlayabilityPatch,
}

/// Ce que la file doit savoir de son appelant tant que le cœur ne garde pas
/// l'état d'Octave : où en sont les compteurs d'`uid`, ce qui a été appris de
/// la lisibilité des titres, les titres gardés sur l'appareil, les tirages.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct QueueEnv {
    /// Le numéro du dernier `uid` donné (`q<n>`) ; à redonner tel que rendu.
    pub uid_seq: u64,
    /// De même pour les entrées d'une session reprise (`r<n>`).
    pub revive_seq: u64,
    /// Des tirages dans [0, 1), relus en boucle ; absents : le hasard de l'hôte.
    #[ts(optional)]
    pub random: Option<Vec<f64>>,
    pub learned: Vec<QueueLearned>,
    /// Les clés des titres gardés sur l'appareil : jamais grisés, jamais sautés.
    pub kept: Vec<String>,
}

/// Les compteurs d'`uid` après l'appel : à redonner au suivant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueCounters {
    pub uid_seq: u64,
    pub revive_seq: u64,
}

impl QueueEnv {
    pub(super) fn book(&self) -> PlayabilityBook {
        let mut book = PlayabilityBook::default();
        book.announce(
            self.learned
                .iter()
                .map(|entry| (entry.key.clone(), entry.patch.clone())),
        );
        book.set_kept(self.kept.iter().cloned());
        book
    }

    fn uids(&self) -> QueueUids {
        QueueUids {
            queue: self.uid_seq,
            revive: self.revive_seq,
        }
    }

    fn runner(self, random: &Random) -> QueueRunner {
        let (uids, book) = (self.uids(), self.book());
        match self.random {
            Some(values) => QueueRunner::scripted(uids, book, values),
            None => QueueRunner::with_random(uids, book, random.clone()),
        }
    }
}

fn counters(uids: QueueUids) -> QueueCounters {
    QueueCounters {
        uid_seq: uids.queue,
        revive_seq: uids.revive,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueCreate {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    pub start_index: i64,
    #[serde(default)]
    pub options: CreateQueueOptions,
    #[serde(default)]
    pub env: QueueEnv,
}

/// Une file, et ce qu'on lui demande (un geste pour `queueApply`, rien pour `queueView`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueAsk {
    pub queue: QueueState,
    #[serde(default)]
    #[ts(optional)]
    pub gesture: Option<QueueGesture>,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueApplied {
    /// La file d'après ; `null` : la même (rien à redire au moteur).
    pub queue: Option<QueueState>,
    pub outcome: QueueOutcome,
    pub uids: QueueCounters,
}

pub fn create(ask: QueueCreate, random: &Random) -> QueueApplied {
    let mut runner = ask.env.runner(random);
    let queue = runner.create(&ask.tracks, ask.start_index, &ask.options);
    QueueApplied {
        queue: Some(queue),
        outcome: QueueOutcome::Changed,
        uids: counters(runner.uids),
    }
}

pub fn apply(ask: QueueAsk, random: &Random) -> Result<QueueApplied, Refusal> {
    let gesture = ask.gesture.ok_or(Refusal("octave_gesture_missing"))?;
    let mut runner = ask.env.runner(random);
    let step = runner.apply(&ask.queue, &gesture);
    Ok(QueueApplied {
        queue: step.queue,
        outcome: step.outcome,
        uids: counters(runner.uids),
    })
}

/// Ce que l'écran lit d'une file — les entrées par leur `uid` (la file, le
/// client l'a déjà).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct QueueView {
    pub current_uid: Option<String>,
    /// Ce qui se lira à la fin naturelle du titre (`peekNext(q, true)`).
    pub next_auto_uid: Option<String>,
    /// Ce que « Suivant » lira (`peekNext(q, false)`).
    pub next_manual_uid: Option<String>,
    /// La file d'attente de l'utilisateur, dans l'ordre où elle se lira.
    pub user_queue: Vec<String>,
    /// La suite du contexte, après la file d'attente — sans les suggestions de la lecture continue.
    pub context_queue: Vec<String>,
    /// Les suggestions de la lecture continue encore à lire, au bout de la suite : leur rubrique à part (S1205).
    /// Absent du JSON quand il n'y en a pas : la forme d'avant ne bouge pas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggested_queue: Vec<String>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub context_kind: crate::wire::FixedStr,
    /// La clé i18n (espace `music`) du titre de la file du contexte.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub context_title_key: crate::wire::FixedStr,
}

pub fn view(ask: QueueAsk) -> QueueView {
    queue_view(&ask.queue, &ask.env.book())
}

/// Ce que l'écran lit d'une file (`queueView`, et l'état d'Octave).
pub fn queue_view(q: &QueueState, book: &PlayabilityBook) -> QueueView {
    let sections = queue_sections(q);
    let uids = |items: Vec<crate::octave::queue::QueueItem>| items.into_iter().map(|item| item.uid).collect();
    let (suggested, context): (Vec<_>, Vec<_>) = sections
        .context_queue
        .into_iter()
        .partition(crate::octave::continuation::tail::is_continued);
    QueueView {
        current_uid: current_item(q).map(|item| item.uid.clone()),
        next_auto_uid: peek_next(q, true, book).map(|item| item.uid),
        next_manual_uid: peek_next(q, false, book).map(|item| item.uid),
        user_queue: uids(sections.user_queue),
        context_queue: uids(context),
        suggested_queue: uids(suggested),
        context_kind: queue_context_kind(q.context_id.as_deref()),
        context_title_key: queue_context_title_key(q.context_id.as_deref()),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PlayabilityAsked {
    #[ts(type = "Record<string, unknown>")]
    pub track: TrackRef,
    /// Ce que le compte peut faire : l'avis d'un titre illisible en dépend.
    #[serde(default)]
    #[ts(optional)]
    pub actions: Option<UnplayableActionsInput>,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PlayabilityTold {
    /// Ce que le titre dit de lui-même (`trackPlayability`).
    pub playability: TrackPlayability,
    /// Grisé et jamais lancé, l'état appris et la copie gardée compris (`isTrackUnavailable`).
    pub unavailable: bool,
    pub notice: Option<UnplayableNotice>,
}

pub fn playability(ask: PlayabilityAsked) -> PlayabilityTold {
    let book = ask.env.book();
    PlayabilityTold {
        playability: track_playability(&ask.track),
        unavailable: is_track_unavailable(&ask.track, &book),
        notice: ask.actions.map(|actions| unplayable_notice(&ask.track, actions)),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ResumeSave {
    pub queue: QueueState,
    /// Le lecteur montre un titre (`snapshot.current`).
    pub has_current: bool,
    pub position_ms: f64,
    /// Au plus tant de titres gardés ; absent : 200.
    #[serde(default)]
    #[ts(optional)]
    pub max: Option<i64>,
}

pub fn save(ask: &ResumeSave) -> Option<SavedPlayback> {
    save_playback(
        &ask.queue,
        ask.has_current,
        ask.position_ms,
        ask.max.unwrap_or(RESUME_MAX_TRACKS),
    )
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ResumeRevive {
    /// Ce que l'appareil avait gardé, tel quel — même illisible.
    #[ts(type = "unknown")]
    pub saved: Unknown,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ResumeRevived {
    /// `null` : la sauvegarde est illisible, rien à reprendre.
    pub revived: Option<RevivedPlayback>,
    /// Où poser le titre repris, EN PAUSE : au début s'il était fini.
    #[ts(type = "number | null")]
    pub restored_at_ms: Option<Value>,
    pub uids: QueueCounters,
}

pub fn revive(ask: ResumeRevive) -> ResumeRevived {
    let mut uids = ask.env.uids();
    let revived = revive_playback(&ask.saved, &mut uids);
    ResumeRevived {
        restored_at_ms: revived.as_ref().map(restored_position),
        revived,
        uids: counters(uids),
    }
}

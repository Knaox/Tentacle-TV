//! La file VIVANTE d'Octave, par la porte : le cœur la GARDE (`OctaveState`),
//! un geste n'envoie plus que lui-même. La file de milliers de titres ne
//! traverse plus à chaque geste : la réponse dit ce qui a changé (l'issue, la
//! révision, la vue par `uid`), et l'instantané entier se lit à la demande.
//!
//! Les intentions sans état (`queueCreate`, `queueApply`, `queueView`) restent
//! pour la parité et pour qui veut jouer une règle hors de la file en cours.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::queue::{QueueLearned, QueueView, queue_view};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::playability::PlayabilityPatch;
use crate::octave::player::shell::act;
use crate::octave::queue::{QueueGesture, QueueOutcome, QueueState, apply_gesture, current_item};
use crate::octave::resume::{RESUME_MAX_TRACKS, SavedPlayback, restored_position, revive_playback, save_playback};
use crate::octave::shuffle_memory;
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// La file en cours, entière : ce qu'un client lit pour la dessiner.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct LiveQueue {
    pub queue: QueueState,
    /// Change à chaque changement de la file.
    pub revision: u64,
    pub view: QueueView,
    /// Une session reprise en pause : où « Lecture » posera le titre.
    #[ts(type = "number | null")]
    pub restored_at_ms: Option<Value>,
}

/// Ce qu'un geste a fait de la file en cours — sans la renvoyer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct LiveStep {
    pub outcome: QueueOutcome,
    /// La file a changé (sinon rien à redire au moteur).
    pub changed: bool,
    pub revision: u64,
    pub view: QueueView,
    /// Le titre en cours après le geste.
    #[ts(type = "Record<string, unknown> | null")]
    pub current: Option<TrackRef>,
    /// Combien d'entrées le geste a ajoutées (la radio sans fin).
    pub added: usize,
}

fn snapshot(octave: &OctaveState) -> LiveQueue {
    LiveQueue {
        queue: octave.queue.clone(),
        revision: octave.revision,
        view: queue_view(&octave.queue, &octave.book),
        restored_at_ms: octave.restored_at_ms.clone(),
    }
}

fn announce(context: &CoreContext, revision: u64) {
    context
        .events
        .emit(&Event::Octave(OctaveEvent::QueueChanged { revision }));
}

pub fn live_queue(context: &CoreContext) -> LiveQueue {
    context.read_state(snapshot)
}

pub fn live_gesture(context: &CoreContext, gesture: &QueueGesture) -> LiveStep {
    let random = context.random.clone();
    // D-49 : l'aléatoire retenu de la playlist lancée, posé avant que la file ne se crée.
    let launch_shuffle =
        shuffle_memory::launched_by(gesture).and_then(|launched| shuffle_memory::before_launch(context, launched));
    let modes_before =
        context.read_state(|octave: &OctaveState| crate::octave::continuation::play_modes::of(&octave.queue));
    let (step, queue_context, shuffle) = context.with_state(|octave: &mut OctaveState| {
        if let Some(on) = launch_shuffle {
            octave.queue.shuffle = on;
        }
        let before = octave.queue.items.len();
        let OctaveState { queue, uids, book, .. } = octave;
        // Les tirages donnés d'avance d'abord (rejeu), sinon le hasard de l'hôte.
        let mut scripted = octave.scripted_draws.take();
        let mut draw = || match scripted.as_mut() {
            Some((values, next)) => {
                let value = values.get(*next % values.len().max(1)).copied().unwrap_or(0.0);
                *next += 1;
                value
            }
            None => random.unit(),
        };
        let step = apply_gesture(queue, gesture, uids, book, &mut draw);
        octave.scripted_draws = scripted;
        let changed = step.queue.is_some();
        if let Some(next) = step.queue {
            // Le titre en cours change : la reprise en attente ne vaut plus
            // (`restoredAtMs` s'efface quand un titre démarre).
            let same_current =
                current_item(&next).map(|item| &item.uid) == current_item(&octave.queue).map(|item| &item.uid);
            if !same_current {
                octave.restored_at_ms = None;
            }
            octave.set_queue(next);
        }
        let step = LiveStep {
            outcome: step.outcome,
            changed,
            revision: octave.revision,
            view: queue_view(&octave.queue, &octave.book),
            current: current_item(&octave.queue).map(|item| item.track.clone()),
            added: octave.queue.items.len().saturating_sub(before),
        };
        (step, octave.queue.context_id.clone(), octave.queue.shuffle)
    });
    if shuffle_memory::moves_shuffle(gesture) {
        shuffle_memory::after_gesture(context, queue_context.as_deref(), shuffle);
    }
    if step.changed {
        announce(context, step.revision);
        crate::octave::continuation::run::settle(context, modes_before);
    }
    step
}

/// « Arrêter » : la file d'attente ET le contexte se vident ; aléatoire et
/// répétition, des réglages, restent (`queueActions.stopAndClear`).
pub fn live_clear(context: &CoreContext) -> LiveStep {
    let step = context.with_state(|octave: &mut OctaveState| {
        let cleared = QueueState {
            shuffle: octave.queue.shuffle,
            repeat: octave.queue.repeat,
            ..QueueState::empty()
        };
        octave.set_queue(cleared);
        octave.restored_at_ms = None;
        LiveStep {
            outcome: QueueOutcome::Changed,
            changed: true,
            revision: octave.revision,
            view: queue_view(&octave.queue, &octave.book),
            current: None,
            added: 0,
        }
    });
    announce(context, step.revision);
    step
}

/// Ce qui a été appris de la lisibilité de titres, et les titres gardés sur l'appareil.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/")]
pub struct LivePlayabilityAsk {
    /// Des états appris (le sondage de l'extension, un refus au moment de lire).
    pub learned: Vec<QueueLearned>,
    /// Les clés des titres gardés sur l'appareil ; absent : inchangées.
    #[ts(optional)]
    pub kept: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct LivePlayabilityTold {
    /// Les clés dont l'état a CHANGÉ : seules leurs rangées se redessinent.
    pub changed: Vec<String>,
}

pub fn live_playability(context: &CoreContext, ask: LivePlayabilityAsk) -> LivePlayabilityTold {
    let changed: Vec<(String, PlayabilityPatch)> = context.with_state(|octave: &mut OctaveState| {
        if let Some(kept) = ask.kept {
            octave.book.set_kept(kept);
        }
        octave
            .book
            .announce(ask.learned.into_iter().map(|entry| (entry.key, entry.patch)))
    });
    let keys: Vec<String> = changed.iter().map(|(key, _)| key.clone()).collect();
    if !keys.is_empty() {
        context
            .events
            .emit(&Event::Octave(OctaveEvent::PlayabilityLearned { keys: keys.clone() }));
    }
    LivePlayabilityTold { changed: keys }
}

/// Ce que l'appareil garde de la file en cours (`savePlayback`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct LiveSaveAsk {
    /// Le lecteur montre un titre.
    pub has_current: bool,
    pub position_ms: f64,
    #[serde(default)]
    #[ts(optional)]
    pub max: Option<i64>,
}

pub fn live_save(context: &CoreContext, ask: &LiveSaveAsk) -> Option<SavedPlayback> {
    context.read_state(|octave: &OctaveState| {
        save_playback(
            &octave.queue,
            ask.has_current,
            ask.position_ms,
            ask.max.unwrap_or(RESUME_MAX_TRACKS),
        )
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct LiveRestored {
    /// La session gardée est devenue la file en cours, EN PAUSE.
    pub restored: bool,
    pub revision: u64,
    pub view: QueueView,
    #[ts(type = "Record<string, unknown> | null")]
    pub current: Option<TrackRef>,
    #[ts(type = "number | null")]
    pub restored_at_ms: Option<Value>,
}

/// Pose la session gardée dans le lecteur (`restorePlayback`) : titre, file,
/// position, EN PAUSE — sans rien charger ni rien jouer : le premier
/// « Lecture » le démarre à sa position. Sans effet si quelque chose est déjà
/// en cours (un geste a précédé la reprise), ou si la sauvegarde est illisible.
pub fn live_restore(context: &CoreContext, saved: &Value) -> LiveRestored {
    act(context, |octave, _, _, _| {
        let busy = octave.player.snapshot.current.is_some();
        let revived = if busy {
            None
        } else {
            revive_playback(saved, &mut octave.uids)
        };
        let item = revived
            .as_ref()
            .and_then(|revived| current_item(&revived.queue).cloned());
        let restored = item.is_some();
        if let (Some(revived), Some(item)) = (revived, item) {
            let at = restored_position(&revived);
            let duration = item.track.field("durationMs").cloned();
            octave.set_queue(revived.queue);
            let player = &mut octave.player;
            let snapshot = &mut player.snapshot;
            snapshot.current = Some(item.track.clone());
            snapshot.wants_play = false;
            snapshot.phase = "paused";
            snapshot.duration_ms.clone_from(&duration);
            snapshot.format = item.track.field("format").cloned();
            snapshot.origin = None;
            snapshot.error = None;
            snapshot.notice = None;
            player.touch();
            player.position.position_ms = at.as_f64().unwrap_or(0.0);
            player.position.duration_ms = duration;
            player.position.running = false;
            octave.restored_at_ms = Some(at);
        }
        LiveRestored {
            restored,
            revision: octave.revision,
            view: queue_view(&octave.queue, &octave.book),
            current: current_item(&octave.queue).map(|item| item.track.clone()),
            restored_at_ms: octave.restored_at_ms.clone().filter(|_| restored),
        }
    })
}

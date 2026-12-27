//! Les GESTES SUR LA FILE vus du lecteur — `octaveQueueActions.ts` et
//! `OctavePlayer.playList` : chacun change la file, puis redit au moteur quel
//! est le SUIVANT (le moteur ne connaît jamais que courant + suivant).

use std::collections::HashMap;

use serde_json::Value;

use super::start::{schedule_next, start_item};
use super::transport::{next, previous_track};
use super::{Cause, Effect};
use crate::octave::listening::MusicScope;
use crate::octave::playability::is_track_unavailable;
use crate::octave::queue::{
    CreateQueueOptions, QueueGesture, QueueState, apply_gesture, carry_user_queue, create_queue, current_item, jump_to,
    patch_tracks,
};
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// Tirage : la suite donnée d'avance s'il y en a une, sinon le hasard de l'hôte.
pub type Draw<'a> = &'a mut dyn FnMut() -> f64;

/// La file a changé (ou non) : au moteur d'apprendre son nouveau suivant.
fn apply(octave: &mut OctaveState, fx: &mut Vec<Effect>, queue: Option<QueueState>, now_ms: f64) {
    if let Some(queue) = queue {
        octave.set_queue(queue);
        schedule_next(octave, fx, now_ms);
    }
}

/// Lit `tracks` à partir de `index`. La file d'attente encore à lire passe
/// avant la suite de ce nouveau contexte.
pub fn play_list(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    tracks: &[TrackRef],
    index: i64,
    context_id: Option<String>,
    draw: Draw<'_>,
    now_ms: f64,
) {
    octave.player.failures = 0;
    octave.launches += 1;
    let options = CreateQueueOptions {
        shuffle: Some(octave.queue.shuffle),
        repeat: Some(octave.queue.repeat),
        context_id,
    };
    let created = create_queue(tracks, index, &options, draw, &mut octave.uids, &octave.book);
    let queue = carry_user_queue(&octave.queue, created);
    start_item(octave, fx, Some(queue), 0.0, Cause::Chosen, "play", now_ms);
}

/// « Aléatoire » d'une tête de liste : l'aléatoire s'allume, un titre au hasard ouvre la file.
pub fn play_shuffled(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    tracks: &[TrackRef],
    context_id: String,
    draw: Draw<'_>,
    now_ms: f64,
) {
    if tracks.is_empty() {
        return;
    }
    if !octave.queue.shuffle {
        let queue = QueueState {
            shuffle: true,
            ..octave.queue.clone()
        };
        octave.set_queue(queue);
    }
    let index = ((*draw)() * tracks.len() as f64).floor() as i64;
    play_list(octave, fx, tracks, index, Some(context_id), draw, now_ms);
}

/// Un geste de file (aléatoire, répétition, « Lire ensuite », retrait, déplacement…).
pub fn queue_gesture(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    gesture: &QueueGesture,
    draw: Draw<'_>,
    now_ms: f64,
) -> usize {
    let before = octave.queue.items.len();
    match gesture {
        // Sans rien en cours, « Lire ensuite » LANCE la liste.
        QueueGesture::PlayNext { tracks } if octave.queue.cursor < 0 => {
            play_list(octave, fx, tracks, 0, None, draw, now_ms)
        }
        // … et « Ajouter à la file d'attente » en fait le contexte, dans l'ordre donné.
        QueueGesture::Enqueue { tracks } if octave.queue.cursor < 0 => {
            let options = CreateQueueOptions {
                shuffle: Some(octave.queue.shuffle),
                repeat: Some(octave.queue.repeat),
                context_id: None,
            };
            let queue = create_queue(tracks, 0, &options, draw, &mut octave.uids, &octave.book);
            start_item(octave, fx, Some(queue), 0.0, Cause::Chosen, "play", now_ms);
        }
        // Clic sur une entrée : elle devient le courant — sauf un titre indisponible, seulement dit.
        QueueGesture::JumpTo { uid } => {
            let target = octave.queue.items.iter().find(|item| item.uid == *uid).cloned();
            if let Some(target) = target.filter(|target| is_track_unavailable(&target.track, &octave.book)) {
                fx.push(Effect::Unavailable(Some(target.track)));
            } else if let Some(next) = jump_to(&octave.queue, uid) {
                start_item(octave, fx, Some(next), 0.0, Cause::Chosen, "play", now_ms);
            }
        }
        // Un nouveau contexte, « Suivant », « Précédent » : ce sont des gestes du LECTEUR, qui démarrent un titre.
        QueueGesture::Launch {
            tracks,
            start_index,
            context_id,
        } => play_list(octave, fx, tracks, *start_index, context_id.clone(), draw, now_ms),
        QueueGesture::Advance { .. } => next(octave, fx, now_ms),
        QueueGesture::Previous { .. } => previous_track(octave, fx, now_ms),
        // Un champ d'un titre (un favori) : la barre et la file le montrent, le moteur n'a rien à apprendre.
        QueueGesture::PatchTracks { key, patch } => {
            if let Some(queue) = patch_tracks(&octave.queue, key, patch) {
                octave.set_queue(queue);
            }
            let current = octave
                .player
                .snapshot
                .current
                .as_ref()
                .filter(|track| track.key() == key);
            if let Some(patched) = current.map(|track| TrackRef::new(track.with(patch.clone()))) {
                octave.player.snapshot.current = Some(patched);
                octave.player.touch();
            }
        }
        _ => {
            let step = {
                let OctaveState { queue, uids, book, .. } = octave;
                apply_gesture(queue, gesture, uids, book, draw)
            };
            apply(octave, fx, step.queue, now_ms);
        }
    }
    octave.queue.items.len().saturating_sub(before)
}

/// Anticipation : prépare les sources (appui, suivant) et prévient l'extension.
/// Un titre qu'on sait illisible ne se prépare jamais.
pub fn prefetch(octave: &mut OctaveState, fx: &mut Vec<Effect>, tracks: &[TrackRef], intent: &str) {
    let playable: Vec<TrackRef> = tracks
        .iter()
        .filter(|track| !is_track_unavailable(track, &octave.book))
        .cloned()
        .collect();
    if playable.is_empty() {
        return;
    }
    // L'intention part telle quelle à l'extension ; seuls l'appui et le suivant préparent la source.
    let source_intent: Option<&'static str> = match intent {
        "press" => Some("play"),
        "next" => Some("next"),
        _ => None,
    };
    fx.push(Effect::Prefetch {
        tracks: playable.clone(),
        intent: intent.to_owned(),
    });
    if let Some(source_intent) = source_intent {
        fx.extend(playable.into_iter().map(|track| Effect::Warm {
            track,
            intent: source_intent,
        }));
    }
}

/// Les copies gardées sur l'appareil : elles se lisent depuis le disque, et ne sont jamais grisées.
pub fn set_kept(octave: &mut OctaveState, fx: &mut Vec<Effect>, kept: HashMap<String, Value>) {
    octave.book.set_kept(kept.keys().cloned());
    if octave.listening.scope == MusicScope::App {
        fx.extend(from_server_now_kept(octave, &kept));
    }
    octave.player.sources.set_kept(kept);
}

/// Une copie qui s'achève pendant l'écoute (`keptCopySwap.ts`) : le titre en cours et le suivant déjà remis au moteur
/// passent au fichier, à la même position. Une perte de réseau ensuite ne coupe plus rien.
fn from_server_now_kept(octave: &OctaveState, kept: &HashMap<String, Value>) -> Vec<Effect> {
    let player = &octave.player;
    // Une écoute posée, pas encore lancée : « Lecture » prendra la copie. Un départ choisit encore sa source.
    if octave.restored_at_ms.is_some() {
        return Vec::new();
    }
    let current = current_item(&octave.queue)
        .filter(|_| !player.snapshot.from_device && !matches!(player.snapshot.phase, "starting" | "error"));
    let next = player
        .next_uid
        .as_ref()
        .filter(|_| !player.next_from_device)
        .and_then(|uid| octave.queue.items.iter().find(|item| item.uid == *uid));
    [current, next]
        .into_iter()
        .flatten()
        .filter(|item| kept.contains_key(item.track.key()) && !player.sources.is_broken(item.track.key()))
        .filter_map(|item| {
            Some(Effect::RefreshSource {
                engine_key: player.engine_keys.get(&item.uid)?.clone(),
                uid: item.uid.clone(),
                track: item.track.clone(),
            })
        })
        .collect()
}

//! Le TRANSPORT : lecture, pause, suivant, précédent, position, volume,
//! arrêt — et les contrôles du système, qui sont exactement ces gestes
//! (`remoteCommands.ts`).

use super::start::{moved_queue, start_item, stop};
use super::{Cause, Effect, EngineCommand};
use crate::octave::listening::MusicScope;
use crate::octave::queue::{PreviousOutcome, QueueState, current_item, previous};
use crate::octave::state::OctaveState;

pub fn toggle_play(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    if octave.player.snapshot.wants_play {
        pause(octave, fx)
    } else {
        resume(octave, fx, now_ms)
    }
}

/// Une pause voulue : la fin d'un appel ne relancera rien.
pub fn pause(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    octave.player.sound.forget();
    quiet(octave, fx);
}

/// La lecture se met en pause, sans dire qui l'a demandé.
pub(super) fn quiet(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    let player = &mut octave.player;
    player.snapshot.wants_play = false;
    // Une pause pendant un départ : le titre reste « en route », en pause dès qu'il arrive.
    if player.snapshot.phase != "starting" {
        player.snapshot.phase = "paused";
    }
    player.touch();
    player.position.running = false;
    fx.push(Effect::Engine(EngineCommand::Pause));
    let position = player.position.position_ms;
    player.reporter.paused(position, fx);
}

/// Le moteur a-t-il PERDU le titre que montre la barre (`engineLoss.ts`) ?
fn engine_lost_current(octave: &OctaveState) -> bool {
    // Pendant un départ, le titre n'est pas encore au moteur : rien n'est perdu.
    if octave.player.snapshot.phase == "starting" {
        return false;
    }
    let key = current_item(&octave.queue).and_then(|item| octave.player.engine_keys.get(&item.uid));
    key.is_some_and(|key| octave.player.engine_track_key.as_ref() != Some(key))
}

/// « Réessayer » : le titre courant, sa source redemandée — un geste, jamais sauté. Sur le téléphone, il repart de là où il
/// s'est tu.
pub fn retry(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    let Some(key) = octave
        .player
        .snapshot
        .current
        .as_ref()
        .map(|track| track.key().to_owned())
    else {
        return;
    };
    octave.player.sources.invalidate(&key);
    let at_ms = match octave.listening.scope {
        MusicScope::App => octave.player.position.position_ms,
        MusicScope::Mode => 0.0,
    };
    start_item(octave, fx, None, at_ms, Cause::Chosen, "retry", now_ms);
}

pub fn resume(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    if octave.player.snapshot.current.is_none() {
        return;
    }
    octave.player.sound.forget();
    if octave.player.snapshot.phase == "error" {
        return retry(octave, fx, now_ms);
    }
    let restored = octave.restored_at_ms.as_ref().map(|at| at.as_f64().unwrap_or(0.0));
    if octave.player.snapshot.phase == "ended" || restored.is_some() {
        return start_item(octave, fx, None, restored.unwrap_or(0.0), Cause::Chosen, "play", now_ms);
    }
    // Le moteur a perdu le titre pendant l'absence de l'app : redonné à sa position.
    if engine_lost_current(octave) {
        let position = octave.player.position.position_ms;
        return start_item(octave, fx, None, position, Cause::Chosen, "play", now_ms);
    }
    octave.player.snapshot.wants_play = true;
    octave.player.touch();
    fx.push(Effect::Engine(EngineCommand::Resume));
}

pub fn next(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    octave.player.failures = 0;
    if let Some(moved) = moved_queue(&octave.queue, false, octave) {
        start_item(octave, fx, Some(moved), 0.0, Cause::Chosen, "play", now_ms);
    }
}

pub fn previous_track(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    match previous(&octave.queue, octave.player.position.position_ms, &octave.book) {
        PreviousOutcome::Restart => seek(octave, fx, 0.0),
        PreviousOutcome::Moved { queue } => start_item(octave, fx, Some(queue), 0.0, Cause::Chosen, "play", now_ms),
    }
}

pub fn seek(octave: &mut OctaveState, fx: &mut Vec<Effect>, position_ms: f64) {
    let clamped = if position_ms.is_nan() {
        0.0
    } else {
        position_ms.max(0.0)
    };
    octave.player.position.position_ms = clamped;
    octave.player.recovery.reset();
    // Sur le téléphone, le widget promet ses boutons jusqu'à la fin du titre : elle vient de bouger.
    if octave.listening.scope == MusicScope::App {
        octave.listening.widget.moved();
        octave.player.touch();
    }
    // Une session reprise, pas encore lancée : la position de reprise bouge, le moteur n'a rien.
    if octave.restored_at_ms.is_some() {
        octave.restored_at_ms = Some(crate::octave::js::number(clamped));
    } else {
        fx.push(Effect::Engine(EngineCommand::Seek {
            position_ms: clamped,
            track_key: None,
        }));
    }
}

pub fn set_volume(octave: &mut OctaveState, fx: &mut Vec<Effect>, volume: f64) {
    let volume = if volume.is_nan() { 0.0 } else { volume.clamp(0.0, 1.0) };
    let snapshot = &mut octave.player.snapshot;
    snapshot.volume = volume;
    // Monter le son d'un lecteur muet lui rend la voix à l'écran. ⚠️ À
    // l'identique : le TypeScript relisait `muted` APRÈS l'avoir éteint, et ne
    // disait donc jamais `setMuted(false)` au moteur — ici non plus.
    if volume > 0.0 {
        snapshot.muted = false;
    }
    octave.player.touch();
    fx.push(Effect::Engine(EngineCommand::SetVolume { volume, gain: None }));
}

pub fn toggle_mute(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    let muted = !octave.player.snapshot.muted;
    octave.player.snapshot.muted = muted;
    octave.player.touch();
    fx.push(Effect::Engine(EngineCommand::SetMuted { muted }));
}

/// « Arrêter » (bouton, notification, application balayée) : la lecture
/// s'arrête, la file d'attente ET le contexte se vident ; aléatoire et
/// répétition, des réglages, restent (`queueActions.stopAndClear`).
pub fn clear(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    let (shuffle, repeat) = (octave.queue.shuffle, octave.queue.repeat);
    stop(octave, fx);
    octave.player.engine_keys.clear();
    octave.player.next_from_device = false;
    octave.set_queue(QueueState {
        shuffle,
        repeat,
        ..QueueState::empty()
    });
    octave.player.snapshot.duration_ms = None;
    octave.player.snapshot.format = None;
    octave.player.touch();
}

/// Les contrôles du SYSTÈME (écran verrouillé, casque, notification) : les gestes de la barre.
pub fn remote(octave: &mut OctaveState, fx: &mut Vec<Effect>, command: &str, now_ms: f64) {
    match command {
        "play" => resume(octave, fx, now_ms),
        "pause" => pause(octave, fx),
        "next" => next(octave, fx, now_ms),
        "stop" => clear(octave, fx),
        _ => previous_track(octave, fx, now_ms),
    }
}

//! Ce que le MOTEUR dit au lecteur — `OctavePlayer.onEngine` : son état,
//! l'enchaînement sans blanc, une source à rafraîchir, les contrôles du système.

use super::model::{EngineCommand, EngineEvent, EngineState, engine_phase};
use super::start::{fail_current, moved_queue, schedule_next, start_item};
use super::transport::remote;
use super::{Cause, Effect};
use crate::octave::listening::MusicScope;
use crate::octave::queue::current_item;
use crate::octave::state::OctaveState;

fn current_engine_key(octave: &OctaveState) -> Option<&String> {
    current_item(&octave.queue).and_then(|item| octave.player.engine_keys.get(&item.uid))
}

/// Une écoute lancée passe au titre suivant ; en pause, rien ne repart seul.
fn going_on(octave: &OctaveState) -> Cause {
    if octave.player.snapshot.wants_play {
        Cause::Chained
    } else {
        Cause::Chosen
    }
}

/// Le même titre, à la même seconde, par le serveur ; en pause s'il l'était.
fn again_from_server(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    let (at_ms, wanted) = (octave.player.position.position_ms, octave.player.snapshot.wants_play);
    let cause = going_on(octave);
    start_item(octave, fx, None, at_ms, cause, "play", now_ms);
    if !wanted {
        octave.player.snapshot.wants_play = false;
        octave.player.touch();
        fx.push(Effect::Engine(EngineCommand::Pause));
    }
}

fn on_state(octave: &mut OctaveState, fx: &mut Vec<Effect>, state: &EngineState, now_ms: f64) {
    let player = &mut octave.player;
    player.engine_track_key.clone_from(&state.track_key);
    // Le volume du moteur, repris une fois (le lecteur naissait avec lui).
    if !player.attached {
        player.attached = true;
        if let Some(volume) = state.volume {
            player.snapshot.volume = volume;
        }
        if let Some(muted) = state.muted {
            player.snapshot.muted = muted;
        }
        player.touch();
    }
    let Some(current) = octave.player.snapshot.current.clone() else {
        return;
    };
    if state.track_key.is_none() || state.track_key.as_ref() != current_engine_key(octave) {
        return;
    }
    // La copie gardée ne s'ouvre pas (fichier abîmé, parti sans que la base le sache) : le serveur, à la même place,
    // plutôt qu'une écoute interrompue. Le serveur non plus : on le dit, et le suivant prend la suite.
    if state.status == "error" && octave.listening.scope == MusicScope::App {
        if octave.player.snapshot.from_device {
            octave.player.sources.kept_broken(current.key());
            return again_from_server(octave, fx, now_ms);
        }
        if octave.player.sources.is_broken(current.key()) {
            let token = octave.player.play_token;
            return fail_current(octave, fx, token, going_on(octave), now_ms);
        }
    }
    let playing = state.status == "playing";
    let player = &mut octave.player;
    let duration = state
        .duration_ms
        .clone()
        .filter(|duration| !duration.is_null())
        .or_else(|| player.snapshot.duration_ms.clone());
    // La progression démarre AVEC le son : rien n'avance tant que le moteur n'a pas dit « playing ».
    player.position.position_ms = state.position_ms;
    player.position.duration_ms.clone_from(&duration);
    player.position.running = playing;
    let phase = engine_phase(&state.status, player.snapshot.phase);
    let error = if state.status == "error" {
        Some("engine")
    } else {
        player.snapshot.error
    };
    let format = state
        .format
        .clone()
        .filter(|format| !format.is_null())
        .or_else(|| player.snapshot.format.clone());
    let changed = phase != player.snapshot.phase
        || error != player.snapshot.error
        || format != player.snapshot.format
        || duration != player.snapshot.duration_ms;
    if changed {
        player.snapshot.phase = phase;
        player.snapshot.error = error;
        player.snapshot.format = format;
        player.snapshot.duration_ms = duration;
        player.touch();
    }
    if playing {
        player.failures = 0;
        if player.next_after_start {
            player.next_after_start = false;
            schedule_next(octave, fx, now_ms);
        }
        let reporter = &mut octave.player.reporter;
        reporter.started(&current, state.position_ms, now_ms, fx);
        reporter.progress(state.position_ms, now_ms, fx);
    }
    if state.status == "ended" {
        on_ended(octave, fx, now_ms);
    }
}

/// Fin sans enchaînement préparé (source du suivant pas encore là) : on démarre le suivant — enchaîné.
fn on_ended(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    if let Some(moved) = moved_queue(&octave.queue, true, octave) {
        return start_item(octave, fx, Some(moved), 0.0, Cause::Chained, "play", now_ms);
    }
    let player = &mut octave.player;
    let (position, duration) = (player.position.position_ms, player.position.duration_ms.clone());
    player.reporter.stopped(position, duration.as_ref(), fx);
    player.snapshot.wants_play = false;
    player.snapshot.phase = "ended";
    player.touch();
    player.position.running = false;
}

/// Enchaînement sans blanc fait par le moteur : la file avance d'une entrée, sans relancer le moteur.
fn on_advanced(octave: &mut OctaveState, fx: &mut Vec<Effect>, to_key: Option<&String>, now_ms: f64) {
    let expected = octave
        .player
        .next_uid
        .as_ref()
        .and_then(|uid| octave.player.engine_keys.get(uid));
    let Some(to_key) = to_key.filter(|key| Some(*key) == expected).cloned() else {
        return;
    };
    let Some(moved) = moved_queue(&octave.queue, true, octave) else {
        return;
    };
    let Some(item) = current_item(&moved).cloned() else {
        return;
    };
    let player = &mut octave.player;
    // Le titre d'avant est allé au bout : sa durée, ou à défaut sa position.
    let duration = player.position.duration_ms.clone();
    let ended_at = duration
        .as_ref()
        .and_then(|d| d.as_f64())
        .unwrap_or(player.position.position_ms);
    player.reporter.stopped(ended_at, duration.as_ref(), fx);
    player.engine_keys.insert(item.uid.clone(), to_key.clone());
    player.engine_track_key = Some(to_key);
    player.play_token += 1;
    let track_duration = item.track.field("durationMs").cloned();
    let snapshot = &mut player.snapshot;
    snapshot.current = Some(item.track.clone());
    snapshot.phase = "playing";
    snapshot.duration_ms.clone_from(&track_duration);
    snapshot.format = item.track.field("format").cloned();
    snapshot.from_device = player.next_from_device;
    snapshot.error = None;
    player.touch();
    player.position.position_ms = 0.0;
    player.position.duration_ms = track_duration;
    player.position.running = true;
    player.next_uid = None;
    octave.set_queue(moved);
    schedule_next(octave, fx, now_ms);
}

pub fn on_engine(octave: &mut OctaveState, fx: &mut Vec<Effect>, event: &EngineEvent, now_ms: f64) {
    match event {
        EngineEvent::State { state } => on_state(octave, fx, state, now_ms),
        EngineEvent::Advanced { to_key, .. } => on_advanced(octave, fx, to_key.as_ref(), now_ms),
        EngineEvent::NeedSource { track_key } => {
            // L'entrée que le moteur tient sous cette clé : sa source est redemandée de zéro.
            let held = octave
                .queue
                .items
                .iter()
                .find(|item| octave.player.engine_keys.get(&item.uid) == Some(track_key))
                .cloned();
            if let Some(item) = held {
                octave.player.sources.invalidate(item.track.key());
                fx.push(Effect::RefreshSource {
                    engine_key: track_key.clone(),
                    uid: item.uid,
                    track: item.track,
                });
            }
        }
        EngineEvent::Remote { command } => remote(octave, fx, command, now_ms),
        EngineEvent::Swapped { origin, .. } => {
            octave.player.snapshot.origin = Some(origin.clone());
            octave.player.touch();
        }
        // `scope` : la coquille (`door/player.rs`) le remet à l'écoute, qui pose aussi son guet.
        EngineEvent::Attach { absolute_sources, .. } => octave.player.absolute_sources = *absolute_sources,
        EngineEvent::AppClosed => crate::octave::listening::account::app_closed(octave, fx),
    }
}

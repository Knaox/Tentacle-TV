//! Une écoute POSÉE dans le lecteur, en pause : celle d'une session quittée (`door/live.rs`), celle que ce compte avait
//! laissée (`octave/listening/account.rs`).

use serde_json::Value;

use crate::octave::queue::{QueueState, current_item};
use crate::octave::state::OctaveState;

/// Pose une file dans le lecteur, EN PAUSE à `at` — sans rien charger ni rien jouer : le premier « Lecture » la lance.
pub fn set_aside(octave: &mut OctaveState, queue: QueueState, at: Value) {
    let Some(item) = current_item(&queue).cloned() else {
        return;
    };
    let duration = item.track.field("durationMs").cloned();
    octave.set_queue(queue);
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

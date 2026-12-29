//! Démarrer un titre, échouer, préparer le suivant — le cœur de
//! `octavePlayer.ts`. Un clic pose AUSSITÔT le titre et « Pause » dans la
//! barre ; le moteur ne reçoit `play` qu'une fois la source connue.

use serde_json::Value;

use super::fade::planned_fade;
use super::{Cause, Effect, EngineCommand, MAX_SKIPS_IN_ROW, PlayerState};
use crate::octave::playability::{PlayabilityPatch, refused};
use crate::octave::queue::{Advanced, QueueItem, QueueState, advance, current_item, peek_next, replace_tracks};
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

impl PlayerState {
    /// L'instantané a changé : les clients le relisent.
    pub fn touch(&mut self) {
        self.revision += 1;
    }
}

/// La file avancée d'un cran, si elle mène à une AUTRE entrée ou rejoue la même.
pub(super) fn moved_queue(q: &QueueState, auto: bool, octave: &OctaveState) -> Option<QueueState> {
    match advance(q, auto, &octave.book)? {
        Advanced::Same => Some(q.clone()),
        Advanced::Moved(queue) => Some(queue),
    }
}

fn duration_of(track: &TrackRef) -> Option<Value> {
    track.field("durationMs").cloned()
}

/// Démarre l'entrée courante de `queue` (`None` : la file en cours) à `start_ms` : ce qu'on écoutait s'arrête là.
pub fn start_item(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    queue: Option<QueueState>,
    start_ms: f64,
    cause: Cause,
    intent: &'static str,
    now_ms: f64,
) {
    if octave.player.snapshot.current.is_some() {
        octave.player.stops_listening(fx);
    }
    octave.player.sound.forget();
    octave.player.recovery.reset();
    octave.player.refreshed_next = None;
    begin_item(octave, fx, queue, start_ms, cause, intent, now_ms);
}

/// Le même départ, sans clore l'écoute d'avant : un titre qui se reprend tout seul (`broken.rs`).
pub(super) fn begin_item(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    queue: Option<QueueState>,
    start_ms: f64,
    cause: Cause,
    intent: &'static str,
    now_ms: f64,
) {
    let item = current_item(queue.as_ref().unwrap_or(&octave.queue)).cloned();
    let Some(item) = item else {
        return stop(octave, fx);
    };
    octave.player.play_token += 1;
    let token = octave.player.play_token;
    octave.restored_at_ms = None;
    if let Some(queue) = queue {
        octave.set_queue(queue);
    }
    // 1 · L'instantané d'abord : titre, pochette et « Pause », dans la même image que le clic.
    let player = &mut octave.player;
    let snapshot = &mut player.snapshot;
    snapshot.current = Some(item.track.clone());
    snapshot.wants_play = true;
    snapshot.phase = "starting";
    snapshot.duration_ms = duration_of(&item.track);
    snapshot.format = item.track.field("format").cloned();
    snapshot.origin = None;
    snapshot.from_device = false;
    snapshot.error = None;
    snapshot.notice = None;
    player.touch();
    player.position.position_ms = start_ms;
    player.position.duration_ms = duration_of(&item.track);
    player.position.running = false;
    player.next_uid = None;
    // 2 · La source : prête (anticipée) → le moteur part tout de suite ; sinon dès qu'elle arrive.
    match player.sources.peek(item.track.key(), now_ms) {
        Some(ready) => launch(octave, fx, &item, ready, start_ms),
        None => fx.push(Effect::WaitSource {
            uid: item.uid.clone(),
            track: item.track.clone(),
            token,
            start_ms,
            cause,
            intent,
        }),
    }
}

pub fn launch(octave: &mut OctaveState, fx: &mut Vec<Effect>, item: &QueueItem, source: Value, start_ms: f64) {
    let player = &mut octave.player;
    player.engine_keys.insert(item.uid.clone(), item.track.key().to_owned());
    let snapshot = &mut player.snapshot;
    snapshot.origin = source.get("origin").and_then(Value::as_str).map(str::to_owned);
    snapshot.from_device = source.get("kept").is_some_and(|kept| !kept.is_null());
    snapshot.format = source
        .get("format")
        .filter(|format| !format.is_null())
        .cloned()
        .or_else(|| item.track.field("format").cloned());
    snapshot.duration_ms = source
        .get("durationMs")
        .filter(|duration| !duration.is_null())
        .cloned()
        .or_else(|| duration_of(&item.track));
    let wants_play = snapshot.wants_play;
    player.touch();
    player.engine_track_key = Some(item.track.key().to_owned());
    fx.push(Effect::Engine(EngineCommand::Play {
        track: item.track.clone(),
        source,
        start_ms,
    }));
    if !wants_play {
        fx.push(Effect::Engine(EngineCommand::Pause));
    }
    player.next_after_start = true;
}

/// Aucune source : on le dit ; un titre CHOISI reste là, l'enchaînement passe
/// au suivant (deux fois d'affilée au plus).
pub fn fail_current(octave: &mut OctaveState, fx: &mut Vec<Effect>, token: u64, cause: Cause, now_ms: f64) {
    if skip_refused(octave, fx, cause, now_ms) {
        return;
    }
    // Rien ne joue : le bouton redevient « Lecture » (qui vaut « Réessayer »).
    let player = &mut octave.player;
    player.snapshot.phase = "error";
    player.snapshot.error = Some("noSource");
    player.snapshot.notice = None;
    player.snapshot.wants_play = false;
    player.touch();
    if cause != Cause::Chained {
        return;
    }
    player.failures += 1;
    if player.failures < MAX_SKIPS_IN_ROW {
        fx.push(Effect::SkipLater { token });
    }
}

/// Le délai du passage au suivant est écoulé : s'il vaut encore, on y passe.
pub fn skip_now(octave: &mut OctaveState, fx: &mut Vec<Effect>, token: u64, now_ms: f64) {
    if token != octave.player.play_token {
        return;
    }
    let cursor = octave.queue.cursor;
    if let Some(moved) = moved_queue(&octave.queue, false, octave).filter(|moved| moved.cursor != cursor) {
        start_item(octave, fx, Some(moved), 0.0, Cause::Chained, "play", now_ms);
    }
}

/// Apprend qu'un titre est illisible et le marque dans la file (elle le sautera).
fn refuse_in_queue(octave: &mut OctaveState, fx: &mut Vec<Effect>, key: &str, reason: &str) {
    if let Some(queue) = replace_tracks(&octave.queue, key, |track| refused(track, Some(reason))) {
        octave.set_queue(queue);
    }
    let patch = PlayabilityPatch {
        playable: "no".to_owned(),
        reason: Some(reason.to_owned()),
    };
    if !octave.book.announce([(key.to_owned(), patch)]).is_empty() {
        fx.push(Effect::Learned(vec![key.to_owned()]));
    }
}

/// La source a REFUSÉ le titre courant : il est grisé dans la file et partout,
/// dit s'il avait été choisi, et la file passe au lisible suivant — tout de
/// suite, sans compter un échec.
fn skip_refused(octave: &mut OctaveState, fx: &mut Vec<Effect>, cause: Cause, now_ms: f64) -> bool {
    let Some(key) = octave
        .player
        .snapshot
        .current
        .as_ref()
        .map(|track| track.key().to_owned())
    else {
        return false;
    };
    let Some(reason) = octave.player.sources.take_refusal(&key) else {
        return false;
    };
    refuse_in_queue(octave, fx, &key, &reason);
    let current = current_item(&octave.queue)
        .map(|item| item.track.clone())
        .or_else(|| octave.player.snapshot.current.clone());
    let player = &mut octave.player;
    player.snapshot.current = current.clone();
    player.snapshot.phase = "error";
    player.snapshot.error = None;
    player.snapshot.notice = None;
    player.snapshot.wants_play = false;
    player.touch();
    if cause != Cause::Chained && current.is_some() {
        fx.push(Effect::Unavailable(current));
    }
    let cursor = octave.queue.cursor;
    if let Some(moved) = moved_queue(&octave.queue, false, octave).filter(|moved| moved.cursor != cursor) {
        start_item(octave, fx, Some(moved), 0.0, Cause::Chained, "play", now_ms);
    }
    true
}

/// Donne au moteur le suivant de la file (préchargement sans blanc), et
/// l'annonce à l'extension.
pub fn schedule_next(octave: &mut OctaveState, fx: &mut Vec<Effect>, now_ms: f64) {
    // Rien ne joue encore : le suivant viendra au démarrage.
    if octave.restored_at_ms.is_some() {
        return;
    }
    let token = octave.player.play_token;
    let Some(next) = peek_next(&octave.queue, true, &octave.book) else {
        octave.player.next_uid = None;
        fx.push(Effect::Engine(EngineCommand::SetNext {
            track: None,
            source: None,
            crossfade_ms: None,
        }));
        return;
    };
    fx.push(Effect::Prefetch {
        tracks: vec![next.track.clone()],
        intent: "next".to_owned(),
    });
    match octave.player.sources.peek(next.track.key(), now_ms) {
        Some(ready) => hand_next(octave, fx, &next.uid, &next.track, Some(ready), token, now_ms),
        None => fx.push(Effect::FetchNext {
            uid: next.uid,
            track: next.track,
            token,
        }),
    }
}

/// La source du suivant est arrivée (ou non) : au moteur, si elle vaut encore.
pub fn hand_next(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    uid: &str,
    track: &TrackRef,
    source: Option<Value>,
    token: u64,
    now_ms: f64,
) {
    if token != octave.player.play_token {
        return;
    }
    let Some(source) = source else {
        // Le suivant refusé par la source : grisé, et la file en annonce un autre.
        if let Some(reason) = octave.player.sources.take_refusal(track.key()) {
            refuse_in_queue(octave, fx, track.key(), &reason);
            schedule_next(octave, fx, now_ms);
        }
        return;
    };
    let crossfade_ms = planned_fade(octave, track, &source);
    let player = &mut octave.player;
    player.next_uid = Some(uid.to_owned());
    player.next_from_device = source.get("kept").is_some_and(|kept| !kept.is_null());
    player.engine_keys.insert(uid.to_owned(), track.key().to_owned());
    fx.push(Effect::Engine(EngineCommand::SetNext {
        track: Some(track.clone()),
        source: Some(source),
        crossfade_ms,
    }));
}

pub fn stop(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    let player = &mut octave.player;
    player.play_token += 1;
    player.sound.forget();
    octave.restored_at_ms = None;
    player.stops_listening(fx);
    fx.push(Effect::Engine(EngineCommand::Stop));
    player.engine_track_key = None;
    player.next_uid = None;
    let snapshot = &mut player.snapshot;
    snapshot.current = None;
    snapshot.wants_play = false;
    snapshot.phase = "idle";
    snapshot.origin = None;
    snapshot.from_device = false;
    snapshot.error = None;
    snapshot.notice = None;
    player.touch();
    player.position = Default::default();
}

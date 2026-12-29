//! CE QUI ARRIVE AU SON SANS QU'ON L'AIT DEMANDÉ, sur le téléphone : le système le coupe ou le rend (`crate::sound`), ou le
//! titre s'interrompt en plein milieu. Le natif dit les faits, tout se décide ici — la même chose sur iPhone et sur
//! Android, JavaScript endormi ou non.

use super::engine::on_ended;
use super::model::{EngineCommand, EngineState};
use super::recovery::at_its_end;
use super::start::{begin_item, fail_current};
use super::transport::{quiet, resume};
use super::{Cause, Effect};
use crate::octave::listening::MusicScope;
use crate::octave::state::OctaveState;
use crate::sound::{SoundFact, SoundVerdict};

/// Un appel, une autre app, un casque débranché (le son est déjà en pause), ou le son rendu.
pub fn heard(octave: &mut OctaveState, fx: &mut Vec<Effect>, fact: SoundFact, now_ms: f64) {
    let playing = octave.player.snapshot.wants_play;
    match octave.player.sound.hear(playing, fact) {
        SoundVerdict::Nothing => {}
        SoundVerdict::Pause => quiet(octave, fx),
        SoundVerdict::Resume => resume(octave, fx, now_ms),
    }
}

/// Une écoute lancée passe au titre suivant ; en pause, rien ne repart seul.
pub(super) fn going_on(octave: &OctaveState) -> Cause {
    if octave.player.snapshot.wants_play {
        Cause::Chained
    } else {
        Cause::Chosen
    }
}

/// Le même titre, repris à `at_ms` ; en pause s'il l'était. Son écoute continue : rien n'en est rapporté comme arrêté.
fn again(octave: &mut OctaveState, fx: &mut Vec<Effect>, at_ms: f64, cause: Cause, now_ms: f64) {
    let wanted = octave.player.snapshot.wants_play;
    begin_item(octave, fx, None, at_ms, cause, "play", now_ms);
    if !wanted {
        octave.player.snapshot.wants_play = false;
        octave.player.touch();
        fx.push(Effect::Engine(EngineCommand::Pause));
    }
}

/// Le titre du moment s'est arrêté avant sa fin : repris, à sa place ou un peu plus loin. Faux : c'était sa vraie fin, ou il
/// n'y a plus rien à tenter.
pub fn recovers(
    octave: &mut OctaveState,
    fx: &mut Vec<Effect>,
    position_ms: f64,
    duration_ms: Option<f64>,
    now_ms: f64,
) -> bool {
    let Some(key) = current_key(octave).filter(|_| octave.listening.scope == MusicScope::App) else {
        return false;
    };
    let duration_ms = duration_ms.or_else(|| octave.player.position.duration_ms.as_ref()?.as_f64());
    let player = &mut octave.player;
    let Some(at_ms) = player.recovery.take(&key, position_ms, duration_ms) else {
        return false;
    };
    // Un second arrêt au même endroit : l'adresse a peut-être périmé, on la redemande.
    if player.recovery.insists() {
        player.sources.invalidate(&key);
    }
    again(octave, fx, at_ms, Cause::Chosen, now_ms);
    true
}

/// Le lecteur du téléphone n'arrive plus à lire. Dans l'ordre : ce titre-ci était fini, c'est son suivant qui ne s'ouvre pas,
/// et il prend la suite comme un titre lancé ; son flux direct refusé, le serveur le relit ; sa copie gardée abîmée, le
/// serveur aussi ; un arrêt en plein milieu, une reprise ; et sinon on le dit, « Lecture » repartira de là.
pub fn stops_reading(octave: &mut OctaveState, fx: &mut Vec<Effect>, state: &EngineState, now_ms: f64) {
    let Some(key) = current_key(octave) else { return };
    let position_ms = stopped_at(octave, state.position_ms);
    let duration_ms = state.duration_ms.as_ref().and_then(|duration| duration.as_f64());
    if at_its_end(position_ms, duration_ms) {
        return on_ended(octave, fx, now_ms);
    }
    // Par le serveur désormais : tant qu'il n'a pas sonné, un échec de plus n'est pas un titre interrompu.
    if octave.player.sources.refuse_direct(&key) {
        octave.player.recovery.reset();
        return again(octave, fx, position_ms, Cause::Chosen, now_ms);
    }
    let cause = going_on(octave);
    if octave.player.snapshot.from_device {
        octave.player.sources.kept_broken(&key);
        octave.player.recovery.reset();
        return again(octave, fx, position_ms, cause, now_ms);
    }
    if recovers(octave, fx, position_ms, duration_ms, now_ms) {
        return;
    }
    let player = &mut octave.player;
    player.position.position_ms = position_ms;
    player.position.running = false;
    player.reporter.paused(position_ms, fx);
    if player.sources.is_broken(&key) {
        let token = player.play_token;
        return fail_current(octave, fx, token, cause, now_ms);
    }
    player.snapshot.phase = "error";
    player.snapshot.error = Some("engine");
    player.snapshot.notice = None;
    player.snapshot.wants_play = false;
    player.touch();
}

/// Le SUIVANT préparé ne s'ouvre pas : son flux direct passe au serveur, sinon une source fraîche. Faux : il a déjà eu la
/// sienne, il sera relancé à la fin de ce titre.
pub fn next_does_not_open(octave: &mut OctaveState, uid: &str, track_key: &str) -> bool {
    let player = &mut octave.player;
    if octave.listening.scope == MusicScope::App && player.refreshed_next.as_deref() == Some(uid) {
        return false;
    }
    player.refreshed_next = Some(uid.to_owned());
    if !player.sources.refuse_direct(track_key) {
        player.sources.invalidate(track_key);
    }
    true
}

/// Un lecteur qui échoue dit parfois 0 : la dernière position connue fait alors foi.
fn stopped_at(octave: &OctaveState, told_ms: f64) -> f64 {
    if told_ms > 0.0 {
        told_ms
    } else {
        octave.player.position.position_ms
    }
}

fn current_key(octave: &OctaveState) -> Option<String> {
    let current = octave.player.snapshot.current.as_ref()?;
    Some(current.key().to_owned())
}

//! CE QUI SUIT L'ÉCOUTE quand la musique est de toute l'app : la sonde de connexion se tait pendant que le son avance, la
//! radio d'une recherche prend la suite, le canal du serveur donne le rythme et dit les titres résolus. Au repos, rien
//! ne tourne : tout part d'un geste, d'une nouvelle du lecteur ou du canal.
//!
//! Le bureau (`MusicScope::Mode`) ne passe pas ici.

use serde_json::{Map, Value};

use super::{Listening, MusicScope, widget};
use crate::connectivity;
use crate::context::CoreContext;
use crate::library::live::server_channel;
use crate::octave::door::music_event;
use crate::octave::player::actions::queue_gesture;
use crate::octave::player::shell::act;
use crate::octave::queue::QueueGesture;
use crate::octave::radio;
use crate::octave::search::listens;
use crate::octave::state::OctaveState;

/// Le lecteur est-il en peine sur une source du SERVEUR ? Une copie gardée qui échoue n'accuse pas le réseau.
fn troubled(phase: &str, from_device: bool) -> bool {
    matches!(phase, "stalled" | "error") && !from_device
}

/// Après tout geste qui a touché la file ou le lecteur.
pub(crate) fn settle(context: &CoreContext) {
    let Some((sounding, suspect)) = context.with_state(|octave: &mut OctaveState| {
        let snapshot = &octave.player.snapshot;
        let Listening { scope, phase, .. } = &mut octave.listening;
        if *scope != MusicScope::App {
            return None;
        }
        let entered = std::mem::replace(phase, snapshot.phase) != snapshot.phase;
        Some((
            snapshot.phase == "playing",
            entered && troubled(snapshot.phase, snapshot.from_device),
        ))
    }) else {
        return;
    };
    connectivity::cadence::set_music(context, sounding);
    if suspect {
        connectivity::monitor::probe_now(context, false);
    }
    radio::settle(context);
    listens::settle(context);
    widget::settle(context);
}

/// Un cœur posé ailleurs (le bureau, un autre téléphone) : les titres de la file le portent aussi.
fn favorites_changed(context: &CoreContext, message: &Value) {
    for change in message["changes"].as_array().into_iter().flatten() {
        let (Some(id), Some(favorite)) = (change["jellyfinId"].as_str(), change["favorite"].as_bool()) else {
            continue;
        };
        let gesture = QueueGesture::PatchTracks {
            key: format!("jf:{id}"),
            patch: Map::from_iter([("favorite".to_owned(), Value::from(favorite))]),
        };
        act(context, |octave, fx, now_ms, draw| {
            queue_gesture(octave, fx, &gesture, draw, now_ms)
        });
    }
}

/// Le canal du serveur : sa réponse au `ping` emporte la progression due (modem déjà réveillé), un titre résolu
/// bascule dans la file et dans le moteur audio.
pub(super) fn listen(context: &CoreContext) {
    let listener = context.clone();
    server_channel::subscribe(context, move |message: &Value| match message["type"].as_str() {
        Some("pong") => act(&listener, |octave, fx, now_ms, _| {
            octave.player.reporter.beat(now_ms, fx)
        }),
        Some("music:resolved" | "music:provider") => {
            music_event(&listener, message);
        }
        Some("music:userdata") => favorites_changed(&listener, message),
        _ => {}
    });
}

//! La lecture continue et les modes retenus, VIVANTS : après chaque geste du lecteur ou de la file (`settle`), les
//! modes changés s'écrivent, et si la file arrive à sa fin la demande part (une tâche du moteur) ; sa réponse
//! s'enfile par le geste `Continue` — le lecteur prépare alors le titre suivant comme pour tout ajout.

use serde_json::{Value, json};

use super::play_modes::{self, PLAY_MODES_KEY, PlayModes};
use super::{CONTINUOUS_KEY, Conditions, SuggestionsRequest, due};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::net::{self, MusicCall};
use crate::octave::player::actions::queue_gesture;
use crate::octave::player::shell::act;
use crate::octave::queue::QueueGesture;
use crate::octave::state::OctaveState;
use crate::octave::track::{Track, TrackRef};

/// La capacité du serveur qui sert la suite d'une file.
pub const CAPABILITY: &str = "music.suggestions";

/// Après un geste : les modes `before` ont-ils changé (ils s'écrivent) ; la suite de la file est-elle à demander.
pub fn settle(context: &CoreContext, before: PlayModes) {
    let after = context.read_state(|octave: &OctaveState| play_modes::of(&octave.queue));
    if after != before {
        let store = context.clone();
        context.tasks.spawn(async move {
            let _ = store
                .services
                .store
                .set(PLAY_MODES_KEY, &play_modes::to_text(after))
                .await;
        });
    }
    check(context);
}

/// La suite de la file, si elle est due : la demande part (une seule à la fois).
pub fn check(context: &CoreContext) {
    let when = Conditions {
        // Le réglage se lit dans la tâche (le stockage répond plus tard) : coupé, elle n'appelle rien.
        enabled: true,
        capability: context.capabilities.server_has(CAPABILITY),
        online: !crate::connectivity::offline_now(context),
    };
    let ask = context.with_state(|octave: &mut OctaveState| {
        let ask = due(&octave.queue, &octave.continuation, when, &octave.book)?;
        octave.continuation.in_flight = true;
        Some(ask)
    });
    if let Some(ask) = ask {
        let background = context.clone();
        context.tasks.spawn(async move { fetch(background, ask).await });
    }
}

/// Le réglage « Lecture continue » de l'appareil : allumé sauf `"0"`.
pub async fn continuous_on(context: &CoreContext) -> bool {
    let stored = context.services.store.get(CONTINUOUS_KEY).await.ok().flatten();
    stored.as_deref() != Some("0")
}

/// Les titres LISIBLES d'une réponse (`MusicSuggestionsResponse.tracks`) : un objet avec une clé.
pub fn tracks_of(answer: &Value) -> Vec<TrackRef> {
    let Some(list) = answer.get("tracks").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(Value::as_object)
        .filter(|map| {
            map.get("key")
                .and_then(Value::as_str)
                .is_some_and(|key| !key.is_empty())
        })
        .map(|map| TrackRef::new(Track(map.clone())))
        .collect()
}

async fn fetch(context: CoreContext, ask: SuggestionsRequest) {
    let tracks = if continuous_on(&context).await {
        let call = MusicCall::Suggestions { body: json!(ask) };
        net::run(&context, call)
            .await
            .map(|answer| tracks_of(&answer))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    act(&context, |octave, fx, now_ms, draw| {
        octave.continuation.in_flight = false;
        let added = if tracks.is_empty() {
            0
        } else {
            let gesture = QueueGesture::Continue { tracks: tracks.clone() };
            queue_gesture(octave, fx, &gesture, draw, now_ms)
        };
        octave
            .continuation
            .offered
            .extend(tracks.iter().map(|track| track.key().to_owned()));
        if added == 0 {
            // Rien de neuf pour cette fin de file : on n'y redemande pas.
            octave.continuation.dry_at = octave.queue.items.last().map(|item| item.uid.clone());
        }
    });
}

/// `music:enrich` du serveur → `enrichChanged` pour la vue (une fois par cœur).
fn listen_enrich(context: &CoreContext) {
    let first =
        context.with_state(|octave: &mut OctaveState| !std::mem::replace(&mut octave.continuation.listening, true));
    if !first {
        return;
    }
    let listener = context.clone();
    crate::library::live::server_channel::subscribe(context, move |message: &Value| {
        if message.get("type").and_then(Value::as_str) != Some("music:enrich") {
            return;
        }
        if let Some(playlist_id) = message.get("playlistId").and_then(Value::as_str) {
            let playlist_id = playlist_id.to_owned();
            listener
                .events
                .emit(&Event::Octave(OctaveEvent::EnrichChanged { playlist_id }));
        }
    });
}

/// Au lancement : les modes retenus de l'appareil, posés sur la file vide (rien en cours) ; et l'écoute de
/// `music:enrich`.
pub async fn restore_play_modes(context: &CoreContext) -> Option<PlayModes> {
    listen_enrich(context);
    let raw = context.services.store.get(PLAY_MODES_KEY).await.ok().flatten();
    let modes = play_modes::parse(raw.as_deref())?;
    act(context, |octave, _, _, _| {
        if play_modes::restore_into(&mut octave.queue, modes) {
            octave.revision += 1;
            octave.player.touch();
        }
    });
    Some(modes)
}

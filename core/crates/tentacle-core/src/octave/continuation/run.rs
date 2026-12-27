//! La lecture continue et les modes retenus, VIVANTS : après chaque geste du lecteur ou de la file (`settle`), les
//! modes changés s'écrivent, et si la file arrive à sa fin la demande part (une tâche du moteur) ; sa réponse
//! s'enfile par le geste `Continue` — le lecteur prépare alors le titre suivant comme pour tout ajout.

use serde_json::{Value, json};

use super::play_modes::{self, PLAY_MODES_KEY, PlayModes};
use super::{CONTINUOUS_KEY, Conditions, SuggestionsRequest, due, page, tail};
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

/// Ce que la lecture continue doit faire après un geste.
enum Next {
    /// La file prend le lot que la page de sa playlist a déjà (S1205) : rien à demander au serveur.
    Adopt,
    Ask(SuggestionsRequest),
}

/// Ce qui ne se lit pas dans la file ; le réglage se lit dans la tâche (le stockage répond plus tard) : coupé,
/// elle n'appelle rien.
pub(super) fn conditions(context: &CoreContext, enabled: bool) -> Conditions {
    Conditions {
        enabled,
        capability: context.capabilities.server_has(CAPABILITY),
        online: !crate::connectivity::offline_now(context),
    }
}

/// La suite de la file, si elle est due : le lot de la page s'adopte, sinon la demande part (une seule à la fois).
pub fn check(context: &CoreContext) {
    let when = conditions(context, true);
    let next = context.with_state(|octave: &mut OctaveState| {
        // Le lot que la file montre sur la page de sa playlist devient celui de la page (une seule vérité).
        if let Some((id, tracks)) = page::shown_by_queue(&octave.queue, &octave.continuation) {
            octave.continuation.pages.entry(id).or_default().tracks = tracks;
        }
        let next = if page::adoption(&octave.queue, &octave.continuation, when).is_some() {
            Next::Adopt
        } else {
            Next::Ask(due(&octave.queue, &octave.continuation, when, &octave.book)?)
        };
        octave.continuation.in_flight = true;
        Some(next)
    });
    let background = context.clone();
    match next {
        Some(Next::Adopt) => {
            context.tasks.spawn(async move { adopt(background).await });
        }
        Some(Next::Ask(ask)) => {
            context.tasks.spawn(async move { fetch(background, ask).await });
        }
        None => {}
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

/// Des titres suggérés au bout de la file, et leur lot noté ; rend combien sont entrés.
fn enqueue_lot(
    octave: &mut OctaveState,
    fx: &mut Vec<crate::octave::player::Effect>,
    tracks: &[TrackRef],
    draw: &mut dyn FnMut() -> f64,
    now_ms: f64,
) -> usize {
    let gesture = QueueGesture::Continue {
        tracks: tracks.to_vec(),
    };
    let added = queue_gesture(octave, fx, &gesture, draw, now_ms);
    tail::record_lot(&octave.queue, &mut octave.continuation.lots, added);
    added
}

async fn fetch(context: CoreContext, ask: SuggestionsRequest) {
    let account = context.read_state(|octave: &OctaveState| octave.continuation.account);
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
        if octave.continuation.account != account {
            return;
        }
        octave.continuation.in_flight = false;
        let added = if tracks.is_empty() {
            0
        } else {
            enqueue_lot(octave, fx, &tracks, draw, now_ms)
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

/// La file prend le lot de la page de sa playlist (S1205). Le réglage coupé : rien, et les pages n'ont plus de lot.
async fn adopt(context: CoreContext) {
    let when = conditions(&context, continuous_on(&context).await);
    let again = act(&context, |octave, fx, now_ms, draw| {
        octave.continuation.in_flight = false;
        if !when.enabled {
            octave.continuation.pages.clear();
            return false;
        }
        let lot = page::adoption(&octave.queue, &octave.continuation, when).map(<[TrackRef]>::to_vec);
        let Some(tracks) = lot else { return false };
        if enqueue_lot(octave, fx, &tracks, draw, now_ms) > 0 {
            return false;
        }
        // Tout le lot est déjà dans la file : il ne vaut plus rien, la file demandera la sienne.
        if let Some(id) = tail::playlist_of(&octave.queue).map(str::to_owned) {
            octave.continuation.pages.remove(&id);
        }
        true
    });
    if again {
        check(&context);
    }
}

/// Le réglage « Lecture continue » vient de changer (S1205). Coupé : les suggestions encore à lire quittent la
/// file, les pages n'ont plus de lot. Allumé : la suite de la file se redemande si elle est due.
pub fn setting_changed(context: &CoreContext, on: bool) {
    if on {
        return check(context);
    }
    act(context, |octave, fx, now_ms, _| {
        octave.continuation.pages.clear();
        if let Some(queue) = tail::without_upcoming(&octave.queue) {
            octave.set_queue(queue);
            crate::octave::player::start::schedule_next(octave, fx, now_ms);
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

//! La COQUILLE du lecteur : elle joue un geste sur l'état, puis exécute ses
//! effets — ordres au moteur (des évènements), attentes de source, rapports
//! d'écoute (des tâches de fond). L'état n'est emprunté que le temps d'un
//! geste : jamais à travers une attente.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::json;

use super::host_sources;
use super::resolution::swap_resolved;
use super::sources::get_source;
use super::start::{fail_current, hand_next, launch, skip_now};
use super::telling::tell_extension;
use super::{CHOSEN_BUDGET_TRIES, Cause, Effect, EngineCommand, RETRY_MAX_WAIT_MS, SKIP_DELAY_MS, SLOW_START_MS};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::net;
use crate::octave::playability::learned_states;
use crate::octave::queue::{QueueItem, current_item};
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// Joue un geste sur l'état d'Octave, puis exécute ce qu'il demande et dit ce
/// qui a changé (l'instantané, la file).
pub fn act<R>(
    context: &CoreContext,
    gesture: impl FnOnce(&mut OctaveState, &mut Vec<Effect>, f64, &mut dyn FnMut() -> f64) -> R,
) -> R {
    let now_ms = context.now_ms() as f64;
    let random = context.random.clone();
    let (told, effects, player_changed, queue_revision, modes_before) =
        context.with_state(|octave: &mut OctaveState| {
            let (player_before, queue_before) = (octave.player.revision, octave.revision);
            let modes_before = crate::octave::continuation::play_modes::of(&octave.queue);
            let mut effects = Vec::new();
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
            let told = gesture(octave, &mut effects, now_ms, &mut draw);
            octave.scripted_draws = scripted;
            let player_changed = (octave.player.revision != player_before).then(|| octave.player.snapshot.clone());
            let queue_revision = (octave.revision != queue_before).then_some(octave.revision);
            (told, effects, player_changed, queue_revision, modes_before)
        });
    let touched = queue_revision.is_some() || player_changed.is_some();
    if let Some(revision) = queue_revision {
        context
            .events
            .emit(&Event::Octave(OctaveEvent::QueueChanged { revision }));
    }
    if let Some(snapshot) = player_changed {
        context
            .events
            .emit(&Event::Octave(OctaveEvent::PlayerChanged { snapshot }));
    }
    for effect in effects {
        execute(context, effect);
    }
    // Les modes retenus et la lecture continue (M-17) : après tout geste qui a touché la file ou le lecteur.
    if touched {
        crate::octave::continuation::run::settle(context, modes_before);
        crate::octave::listening::follow::settle(context);
    }
    told
}

fn engine(context: &CoreContext, command: EngineCommand) {
    let (absolute, scope) =
        context.read_state(|octave: &OctaveState| (octave.player.absolute_sources, octave.listening.scope));
    let for_host = |command| {
        if absolute {
            host_sources::for_host(context, command)
        } else {
            command
        }
    };
    // Un titre que l'appareil a résolu lui-même : son flux direct, quand c'est sûr. Le téléphone garde le serveur en
    // repli : l'adresse de celui-ci doit déjà être absolue, et ses en-têtes ne valent que pour elle (`fallbackUrl`).
    #[cfg(not(target_arch = "wasm32"))]
    let command = {
        use crate::octave::client_fetch::agent::adopt_direct;
        use crate::octave::listening::MusicScope;
        match scope {
            MusicScope::App => adopt_direct(context, for_host(command)),
            MusicScope::Mode => for_host(adopt_direct(context, command)),
        }
    };
    #[cfg(target_arch = "wasm32")]
    let command = {
        let _ = scope;
        for_host(command)
    };
    context.events.emit(&Event::Octave(OctaveEvent::Engine { command }));
}

fn is_current(context: &CoreContext, token: u64) -> bool {
    context.read_state(|octave: &OctaveState| octave.player.play_token == token)
}

fn set_notice(context: &CoreContext, notice: Option<&'static str>) {
    act(context, |octave, _, _, _| {
        if octave.player.snapshot.notice != notice {
            octave.player.snapshot.notice = notice;
            octave.player.touch();
        }
    });
}

/// Attend la source du titre en cours : avis si elle tarde, nouveaux essais si
/// l'extension a dit « réessaie plus tard » (`sourceRetry.ts`), puis le lance —
/// ou échoue.
async fn wait_for_source(
    context: CoreContext,
    uid: String,
    track: TrackRef,
    token: u64,
    start_ms: f64,
    cause: Cause,
    intent: &'static str,
) {
    let settled = Rc::new(Cell::new(false));
    let (late, watched) = (context.clone(), settled.clone());
    context.timers.after(SLOW_START_MS, move || {
        if !watched.get() && is_current(&late, token) {
            set_notice(&late, Some("retrySoon"));
        }
    });
    let mut source = get_source(&context, &track, intent).await;
    if !is_current(&context, token) {
        return;
    }
    let mut tries = if cause == Cause::Chosen { CHOSEN_BUDGET_TRIES } else { 1 };
    while source.is_none() {
        let hint = context.with_state(|octave: &mut OctaveState| octave.player.sources.take_retry_hint(track.key()));
        let Some(hint) = hint.filter(|_| tries >= 1) else {
            break;
        };
        set_notice(&context, Some("retrySoon"));
        context.timers.wait(hint.clamp(0.0, RETRY_MAX_WAIT_MS) as u64).await;
        if !is_current(&context, token) {
            return;
        }
        source = get_source(&context, &track, intent).await;
        if !is_current(&context, token) {
            return;
        }
        tries -= 1;
    }
    settled.set(true);
    act(&context, |octave, fx, now_ms, _| {
        octave.player.sources.take_retry_hint(track.key());
        if octave.player.snapshot.notice.is_some() {
            octave.player.snapshot.notice = None;
            octave.player.touch();
        }
        match source {
            // L'entrée telle qu'elle était au DÉPART (le jeton dit qu'elle est toujours la courante) : un titre
            // résolu entre-temps part au moteur sous la clé qu'il avait alors, comme dans le TypeScript.
            Some(source) => {
                let item = QueueItem {
                    uid: uid.clone(),
                    track: track.clone(),
                    suggested: false,
                };
                launch(octave, fx, &item, source, start_ms);
            }
            None => fail_current(octave, fx, token, cause, now_ms),
        }
    });
}

/// Ce que le lecteur dit aux extensions, noté pour le banc de trace ; faux : pas de banc.
#[cfg(test)]
fn told_to_extensions(context: &CoreContext, effect: &Effect) -> bool {
    let Some(probe) = context.read_state(|octave: &OctaveState| octave.player.sources.probe.clone()) else {
        return false;
    };
    match effect {
        Effect::Prefetch { tracks, intent } => {
            let keys: Vec<&str> = tracks.iter().map(|track| track.key()).collect();
            probe.prefetch.borrow_mut().push(format!("{intent}:{}", keys.join(",")));
        }
        Effect::ExternalPlayed(track) => probe.played.borrow_mut().push(track.key().to_owned()),
        _ => {}
    }
    true
}

fn execute(context: &CoreContext, effect: Effect) {
    let background = context.clone();
    match effect {
        Effect::Engine(command) => engine(context, command),
        Effect::Report {
            item_id,
            position_ms,
            event,
            completed,
        } => {
            // Le client se prend ICI : un arrêt dit en changeant de compte reste à celui qui s'en va.
            let sent = net::report(context, item_id, position_ms, event, completed);
            context.tasks.spawn(sent);
        }
        Effect::WaitSource {
            uid,
            track,
            token,
            start_ms,
            cause,
            intent,
        } => {
            context
                .tasks
                .spawn(wait_for_source(background, uid, track, token, start_ms, cause, intent));
        }
        Effect::FetchNext { uid, track, token } => {
            context.tasks.spawn(async move {
                let source = get_source(&background, &track, "next").await;
                act(&background, |octave, fx, now_ms, _| {
                    hand_next(octave, fx, &uid, &track, source, token, now_ms)
                });
            });
        }
        Effect::Warm { track, intent } => {
            context.tasks.spawn(async move {
                let _ = get_source(&background, &track, intent).await;
            });
        }
        Effect::SkipLater { token } => {
            context.timers.after(SKIP_DELAY_MS, move || {
                act(&background, |octave, fx, now_ms, _| skip_now(octave, fx, token, now_ms))
            });
        }
        Effect::RefreshSource { engine_key, uid, track } => {
            context.tasks.spawn(async move {
                let Some(source) = get_source(&background, &track, "play").await else {
                    return;
                };
                // La source garde la clé que le MOTEUR connaît pour ce titre.
                let mut swapped = source.clone();
                swapped["trackKey"] = json!(engine_key);
                engine(
                    &background,
                    EngineCommand::SwapSource {
                        track_key: engine_key,
                        source: swapped,
                    },
                );
                let from_device = source.get("kept").is_some_and(|kept| !kept.is_null());
                act(&background, |octave, _, _, _| {
                    if octave.player.next_uid.as_deref() == Some(uid.as_str()) {
                        octave.player.next_from_device = from_device;
                    }
                    let is_current = current_item(&octave.queue).is_some_and(|item| item.uid == uid);
                    if is_current && octave.player.snapshot.from_device != from_device {
                        octave.player.snapshot.from_device = from_device;
                        octave.player.touch();
                    }
                });
            });
        }
        Effect::Unavailable(track) => context
            .events
            .emit(&Event::Octave(OctaveEvent::TrackUnavailable { track })),
        Effect::Learned(keys) => {
            let states = context.read_state(|octave: &OctaveState| learned_states(&keys, &octave.book));
            context
                .events
                .emit(&Event::Octave(OctaveEvent::PlayabilityLearned { keys, states }));
        }
        // Ce que le lecteur dit à l'extension de musique : jamais bloquant, jamais une erreur.
        Effect::Prefetch { .. } | Effect::ExternalPlayed(_) => {
            #[cfg(test)]
            if told_to_extensions(context, &effect) {
                return;
            }
            context.tasks.spawn(tell_extension(background, effect));
        }
        Effect::SwapResolved {
            resolved,
            live,
            now_uid,
        } => {
            context.tasks.spawn(async move {
                let Some(source) = get_source(&background, &resolved, "play").await else {
                    return;
                };
                act(&background, |octave, fx, _, _| {
                    swap_resolved(octave, fx, &resolved, &live, now_uid.as_ref(), &source);
                });
            });
        }
    }
}

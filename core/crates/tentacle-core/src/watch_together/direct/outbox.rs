//! Ce qui SORT en direct : les messages du moteur, traduits en appels
//! `/SyncPlay/…` et portés à Jellyfin DANS L'ORDRE (une seule tâche vide la
//! file), et l'heure du serveur, relevée par `/GetUtcTime`.

use serde_json::Value;

use super::super::constants::{WT_CLOCK_BURST_COUNT, WT_CLOCK_BURST_SPACING_MS, WT_CLOCK_SAMPLE_MS};
use super::super::journal;
use super::super::messages::WtClientMessage;
use super::super::syncplay::{SET_NEW_QUEUE, SyncPlayCall, parse_utc_time_response};
use super::state::{WtDirect, is_current};
use super::{launch, program};
use crate::context::CoreContext;
use crate::jellyfin::{JellyfinError, JellyfinRequest};

/// Deux retours dans le groupe après un refus ne se suivent pas de plus près (ms).
const RESTORE_GAP_MS: f64 = 10_000.0;

/// Un message du moteur : traduit, mis en file, porté.
pub fn send(context: &CoreContext, message: &WtClientMessage) {
    let now = context.now_ms() as f64;
    let (calls, relaunched, watching) = context.with_state(|direct: &mut WtDirect| {
        let before = direct.watched.clone();
        let relaunched = match message {
            WtClientMessage::Presence {
                in_playback, item_id, ..
            } => {
                let watched = item_id.as_deref().filter(|_| *in_playback);
                direct.watches(watched).then(|| watched.map(str::to_owned)).flatten()
            }
            _ => None,
        };
        let server_now = direct.clock.server_now(now);
        let calls = direct
            .adapter
            .as_mut()
            .map(|adapter| adapter.translate(message, server_now))
            .unwrap_or_default();
        // Le lecteur s'est ouvert ou fermé : `Some(le titre quitté, s'il y en a un)`.
        let left = before.clone().filter(|_| direct.watched.is_none());
        (calls, relaunched, (before != direct.watched).then_some(left))
    });
    carry(context, calls);
    if let Some(left) = watching {
        program::watching_changed(context, left);
    }
    if let Some(item_id) = relaunched {
        launch::relaunch(context, item_id);
    }
}

/// Les appels qui font revenir l'appareil dans son groupe, s'il en a un (`SyncPlayAdapter::restore`).
pub(super) fn restore(context: &CoreContext) -> Vec<SyncPlayCall> {
    context.with_state(|direct: &mut WtDirect| {
        let watching = direct.watched.is_some();
        direct
            .adapter
            .as_mut()
            .map(|adapter| adapter.restore(watching))
            .unwrap_or_default()
    })
}

/// Met ces appels en file, et la vide.
pub(super) fn carry(context: &CoreContext, calls: Vec<SyncPlayCall>) {
    let start = context.with_state(|direct: &mut WtDirect| {
        direct.calls.extend(calls);
        let start = !direct.sending && !direct.calls.is_empty();
        direct.sending |= start;
        start
    });
    if start {
        let task = context.clone();
        context.tasks.spawn(async move { drain(task).await });
    }
}

/// Porte les appels en file, un à la fois. Un appel refusé ou perdu n'arrête pas la file : le
/// groupe redira son état, le moteur redemandera.
async fn drain(context: CoreContext) {
    loop {
        let call = context.with_state(|direct: &mut WtDirect| {
            let call = direct.calls.pop_front();
            direct.sending = call.is_some();
            call
        });
        let Some(call) = call else { return };
        let Ok(jellyfin) = context.jellyfin() else { continue };
        let mut request = JellyfinRequest::post(call.path);
        if !call.body.is_null() {
            request = request.json(&call.body);
        }
        let outcome = jellyfin.execute(request).await;
        match &outcome {
            Ok(()) if call.path == "/SyncPlay/Ping" => {}
            Ok(()) => journal::note(format_args!("demandé : {}", call.path)),
            Err(error) => journal::alert(format_args!("demandé : {} → refusé ({error:?})", call.path)),
        }
        if outcome.is_err_and(|error| error == JellyfinError::Forbidden) {
            come_back(&context, call);
        } else if call.path == SET_NEW_QUEUE {
            launch::check_answer(&context, call);
        }
    }
}

/// « Interdit » : Jellyfin ne compte plus l'appareil dans le groupe (sa socket est tombée, et n'a pas
/// encore dit sa chute ici). Il y revient et redemande — une fois : un vrai refus ne tourne pas en rond.
fn come_back(context: &CoreContext, call: SyncPlayCall) {
    let now = context.now_ms() as f64;
    let first = context.with_state(|direct: &mut WtDirect| {
        let first = direct.running && now - direct.restored_at > RESTORE_GAP_MS;
        if first {
            direct.restored_at = now;
        }
        first
    });
    if first && !matches!(call.path, "/SyncPlay/Join" | "/SyncPlay/New" | "/SyncPlay/Leave") {
        let mut calls = restore(context);
        calls.push(call);
        context.with_state(|direct: &mut WtDirect| {
            for call in calls.into_iter().rev() {
                direct.calls.push_front(call);
            }
        });
    }
}

/// Un relevé de l'heure du serveur, tout de suite.
pub fn sample_clock(context: &CoreContext) {
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    let task = context.clone();
    context.tasks.spawn(async move { sample(&task, generation).await });
}

async fn sample(context: &CoreContext, generation: u64) {
    let Ok(jellyfin) = context.jellyfin() else { return };
    let sent = context.now_ms() as f64;
    let Ok(body) = jellyfin.get::<Value>("/GetUtcTime", &[]).await else {
        return;
    };
    let received = context.now_ms() as f64;
    let Some((server_received, server_sent)) = parse_utc_time_response(&body) else {
        return;
    };
    context.with_state(|direct: &mut WtDirect| {
        if direct.running && direct.generation == generation {
            direct
                .clock
                .record_exchange(sent, server_received, server_sent, received);
        }
    });
}

/// L'horloge du canal : une rafale à l'ouverture (le meilleur échantillon fait foi), puis un relevé de loin en loin.
pub(super) fn start_clock(context: &CoreContext, generation: u64) {
    let task = context.clone();
    let handle = context.tasks.spawn(async move {
        for _ in 0..WT_CLOCK_BURST_COUNT {
            if !is_current(&task, generation) {
                return;
            }
            sample(&task, generation).await;
            task.timers.wait(WT_CLOCK_BURST_SPACING_MS as u64).await;
        }
        while is_current(&task, generation) {
            task.timers.wait(WT_CLOCK_SAMPLE_MS as u64).await;
            sample(&task, generation).await;
        }
    });
    context.with_state(|direct: &mut WtDirect| direct.sampling = Some(handle));
}

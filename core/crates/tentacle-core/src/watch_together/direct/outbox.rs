//! Ce qui SORT en direct : les messages du moteur, traduits en appels
//! `/SyncPlay/…` et portés à Jellyfin DANS L'ORDRE (une seule tâche vide la
//! file), et l'heure du serveur, relevée par `/GetUtcTime`.

use serde_json::Value;

use super::super::constants::{WT_CLOCK_BURST_COUNT, WT_CLOCK_BURST_SPACING_MS, WT_CLOCK_SAMPLE_MS};
use super::super::messages::WtClientMessage;
use super::super::syncplay::parse_utc_time_response;
use super::state::{WtDirect, is_current};
use crate::context::CoreContext;
use crate::jellyfin::JellyfinRequest;

/// Un message du moteur : traduit, mis en file, porté.
pub fn send(context: &CoreContext, message: &WtClientMessage) {
    let now = context.now_ms() as f64;
    let start = context.with_state(|direct: &mut WtDirect| {
        if let WtClientMessage::Presence { in_playback, .. } = message {
            direct.watching = *in_playback;
        }
        let server_now = direct.clock.server_now(now);
        let calls = direct
            .adapter
            .as_mut()
            .map(|adapter| adapter.translate(message, server_now))
            .unwrap_or_default();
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
        let _ = jellyfin.execute(request).await;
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

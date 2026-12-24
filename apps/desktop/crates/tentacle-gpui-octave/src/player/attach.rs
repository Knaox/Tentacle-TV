//! L'attache du lecteur d'Octave au moteur Tentacle, à sa naissance.
use std::rc::Rc;

use gpui::Context;
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use super::runtime::OctavePlayer;
use super::state::QueueShown;
use crate::audio::port::AudioPort;
use crate::data::door;

/// L'attache au moteur Tentacle : sources absolues, transition douce, état de départ, la file.
pub(super) fn attach(port: &Rc<dyn AudioPort>, cx: &mut Context<OctavePlayer>) {
    let (volume, muted) = port.initial();
    let absolute = port.absolute_sources();
    let client = engine::client(cx);
    cx.spawn(async move |this, cx| {
        let _ = door::engine_news(&client, json!({ "type": "attach", "absoluteSources": absolute })).await;
        if absolute {
            // Le bureau joint des hôtes tiers et lit un flux direct : il exécute lui-même les requêtes
            // qu'une extension lui délègue (`octave/client_fetch`).
            let enable = json!({ "type": "extension", "call": "clientFetch", "enabled": true, "directStreams": true });
            let _ = door::ask(&client, enable).await;
        }
        if let Ok(settings) = door::ask(&client, json!({ "type": "deviceSettings" })).await
            && let Some(ms) = settings.get("crossfadeMs").and_then(Value::as_f64)
        {
            let _ = door::player(&client, json!({ "do": "setCrossfade", "ms": ms })).await;
        }
        let idle = json!({ "type": "state", "state": { "status": "idle", "trackKey": null, "positionMs": 0,
                "volume": volume, "muted": muted } });
        if let Ok(told) = door::engine_news(&client, idle).await {
            let _ = this.update(cx, |player, cx| player.apply(&told, cx));
        }
        // La répétition et l'aléatoire retenus par l'appareil, sur la file vide (M-17 : l'app quittée les perdait).
        let _ = door::ask(&client, json!({ "type": "playModesRestore" })).await;
        if let Ok(live) = door::live_queue(&client).await {
            let _ = this.update(cx, |player, cx| {
                player.queue = QueueShown::read(&live);
                player.queue_epoch += 1;
                cx.notify();
            });
        }
    })
    .detach();
}

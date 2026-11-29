//! La copie GARDÉE d'abord — `offline/keptSources.ts` (et l'écran Dioxus, `offline/sources.rs`) : chaque titre
//! COMPLET du compte de l'appareil est remis au lecteur du moteur avec SA source (`octave.offlineSource`) ; le
//! lecteur la prend sans rien demander au serveur (`player › kept`). Le fichier est celui que le moteur hors ligne
//! a revérifié sur le disque (`offline.musicSource` : présent, taille exacte) ; sans lui, la source garde
//! l'adresse du serveur. Remis à chaque changement de l'ensemble des titres complets, jamais à chaque progrès.

use gpui::{App, Global};
use serde_json::{Map, Value, json};
use tentacle_client::{Client, OfflineIntent};
use tentacle_gpui_kit::engine;

use super::door;

/// Les clés des titres complets déjà remis au lecteur.
#[derive(Default)]
struct Given(Option<Vec<String>>);

impl Global for Given {}

async fn offline_ask(client: &Client, intent: Value) -> Option<Value> {
    let typed: OfflineIntent = serde_json::from_value(intent).ok()?;
    let answer = client.ask(typed).await.ok()?;
    serde_json::to_value(&answer).ok()?.get("data").cloned()
}

async fn give(client: Client, complete: Vec<Value>) {
    let mut sources = Map::new();
    for kept in complete {
        let Some(key) = kept["trackKey"].as_str().map(str::to_owned) else {
            continue;
        };
        let local = offline_ask(&client, json!({ "type": "musicSource", "trackKey": key }))
            .await
            .and_then(|path| path.as_str().map(str::to_owned));
        let mut ask = json!({ "type": "offlineSource", "kept": kept, "userId": "" });
        if let Some(local) = local {
            ask["localUri"] = Value::String(local);
        }
        if let Some(source) = door::ask(&client, ask)
            .await
            .ok()
            .and_then(|told| told.get("source").cloned())
        {
            sources.insert(key, source);
        }
    }
    let _ = door::player(&client, json!({ "do": "kept", "sources": sources })).await;
}

/// Les titres gardés relus : s'ils ne sont plus les mêmes COMPLETS, le lecteur reçoit leurs sources.
pub fn sync(tracks: &Value, cx: &mut App) {
    let complete: Vec<Value> = tracks
        .as_array()
        .into_iter()
        .flatten()
        .filter(|kept| kept["status"] == "complete")
        .cloned()
        .collect();
    // La tenue à jour des playlists gardées suit les fins de transfert (et fait le relevé de l'ouverture) — une
    // fois la musique gardée posée (elle se pose juste après cet appel).
    let count = complete.len();
    cx.defer(move |cx| super::offline_sync::after_reload(count, cx));
    let mut keys: Vec<String> = complete
        .iter()
        .filter_map(|kept| kept["trackKey"].as_str().map(str::to_owned))
        .collect();
    keys.sort();
    let given = cx.default_global::<Given>();
    if given.0.as_ref() == Some(&keys) {
        return;
    }
    given.0 = Some(keys);
    let client = engine::client(cx);
    cx.spawn(async move |_| give(client, complete).await).detach();
}

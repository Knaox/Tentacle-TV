//! L'AGENT des requêtes déléguées — le port de `clientFetchAgent.ts`
//! (api-client), de `phoneDelegation.ts` / `mobileManifests.ts` (mobile) et de
//! la coquille du bureau : le serveur pousse sur le canal de l'appareil les
//! requêtes qu'une extension lui confie (`plugin:clientFetch`) ; le cœur les
//! juge contre le manifeste qu'IL a lu (jamais une liste venue d'un message),
//! les exécute sous le plafond de l'appareil et rend la réponse au serveur
//! (`POST /api/client-fetch/<id>`). Un échec revient `refused` : l'extension
//! passe alors par le serveur, jamais d'attente sans fin.
//!
//! L'hôte l'allume (`octave.clientFetch`) quand il sait lire le flux direct qui
//! en résulte ; éteint, rien n'est écouté ni annoncé.

use std::collections::HashMap;

use serde_json::Value;

use super::direct_source::with_direct_source;
use super::policy::{ClientFetchManifest, check_request, read_manifest};
use super::quota::ClientFetchQuota;
use super::run::{refused, run};
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::library::live::server_channel;
use crate::octave::player::model::EngineCommand;

/// Le message du serveur, et la route de la réponse (contrat `pluginClientFetch.ts`, gelé).
pub const CLIENT_FETCH_MESSAGE: &str = "plugin:clientFetch";
pub const CLIENT_FETCH_REPLY_ROUTE: &str = "/api/client-fetch";
/// L'en-tête par lequel l'appareil s'annonce capable, sur les appels d'extension.
pub const CLIENT_FETCH_ANNOUNCE_HEADER: &str = "x-tentacle-client-fetch";
/// Les manifestes se relisent en fond passé ce délai (le clic ne paie jamais leur lecture).
const MANIFESTS_TTL_MS: i64 = 5 * 60_000;

#[derive(Default)]
pub struct ClientFetchState {
    pub enabled: bool,
    /// L'hôte lit-il un flux DIRECT (`PlaybackSource.direct`) ?
    pub direct_streams: bool,
    subscribed: bool,
    manifests: Option<HashMap<String, ClientFetchManifest>>,
    manifests_at: i64,
    loading: bool,
    quota: ClientFetchQuota,
}

/// Allume ou éteint l'agent ; un autre compte (ou un autre serveur) relit les manifestes.
pub fn configure(context: &CoreContext, enabled: bool, direct_streams: bool) {
    let subscribe = context.with_state(|state: &mut ClientFetchState| {
        state.enabled = enabled;
        state.direct_streams = enabled && direct_streams;
        state.manifests = None;
        state.manifests_at = 0;
        let first = enabled && !state.subscribed;
        state.subscribed |= enabled;
        first
    });
    if subscribe {
        let listener = context.clone();
        server_channel::subscribe(context, move |message| on_message(&listener, message));
    }
    if enabled && server_channel::start(context) {
        warm(context);
    }
}

/// Un autre compte : ses manifestes se reliront à la première requête.
pub fn forget_manifests(context: &CoreContext) {
    context.with_state(|state: &mut ClientFetchState| {
        state.manifests = None;
        state.manifests_at = 0;
    });
}

pub fn announcing(context: &CoreContext) -> bool {
    context.read_state(|state: &ClientFetchState| state.enabled)
}

/// Le message est-il une requête déléguée bien formée ? (le canal n'est pas cru sur parole)
fn job_of(message: &Value) -> Option<(String, String, Value)> {
    if message.get("type")?.as_str()? != CLIENT_FETCH_MESSAGE {
        return None;
    }
    let id = message.get("id")?.as_str()?;
    // `/^[0-9a-f-]{36}$/` : un identifiant du serveur, en minuscules.
    let shaped = id.len() == 36 && id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f' | b'-'));
    let plugin = message.get("pluginId")?.as_str()?;
    let request = message
        .get("request")
        .filter(|request| request.get("url").is_some_and(Value::is_string))?;
    shaped.then(|| (id.to_owned(), plugin.to_owned(), request.clone()))
}

fn on_message(context: &CoreContext, message: &Value) {
    if !announcing(context) {
        return;
    }
    let Some((id, plugin, request)) = job_of(message) else {
        return;
    };
    let task = context.clone();
    let _ = context
        .tasks
        .spawn(async move { answer(&task, &id, &plugin, &request).await });
}

async fn answer(context: &CoreContext, id: &str, plugin: &str, request: &Value) {
    let outcome = match manifest_of(context, plugin).await {
        None => refused("refused"),
        Some(manifest) => match check_request(request, &manifest) {
            Err(_) => refused("refused"),
            Ok(checked) => {
                let now = context.now_ms();
                if context.with_state(|state: &mut ClientFetchState| state.quota.take(plugin, now)) {
                    let outcome = run(context, &checked, &manifest).await;
                    context.with_state(|state: &mut ClientFetchState| state.quota.release(plugin));
                    outcome
                } else {
                    refused("budget")
                }
            }
        },
    };
    if let Ok(server) = context.tentacle() {
        let path = format!("{CLIENT_FETCH_REPLY_ROUTE}/{id}");
        let request = server.request(HttpMethod::Post, &path, &[]).json(&outcome);
        let _ = server.send(request, &path).await;
    }
}

/// Le manifeste de `plugin` ; la liste d'avant sert pendant qu'elle se relit en fond.
pub async fn manifest_of(context: &CoreContext, plugin: &str) -> Option<ClientFetchManifest> {
    let (known, stale) = context.read_state(|state: &ClientFetchState| {
        let stale = context.now_ms() - state.manifests_at >= MANIFESTS_TTL_MS;
        (state.manifests.as_ref().map(|all| all.get(plugin).cloned()), stale)
    });
    match known {
        Some(found) => {
            if stale {
                warm(context);
            }
            found
        }
        None => {
            refresh(context).await;
            context.read_state(|state: &ClientFetchState| state.manifests.as_ref()?.get(plugin).cloned())
        }
    }
}

/// Les manifestes, lus maintenant si personne ne les lit déjà (sans attendre).
pub fn warm(context: &CoreContext) {
    let task = context.clone();
    let _ = context.tasks.spawn(async move { refresh(&task).await });
}

async fn refresh(context: &CoreContext) {
    let busy = context.with_state(|state: &mut ClientFetchState| std::mem::replace(&mut state.loading, true));
    if busy {
        return;
    }
    let read = async {
        let server = context.tentacle().ok()?;
        server.get::<Value>("/api/plugins/active").await.ok()
    };
    let list = read.await;
    let at = context.now_ms();
    context.with_state(|state: &mut ClientFetchState| {
        state.loading = false;
        // Une lecture ratée ne garde rien de nouveau : la liste d'avant reste.
        let Some(list) = list.as_ref().and_then(Value::as_array) else {
            return;
        };
        let manifests = list
            .iter()
            .filter_map(|entry| {
                let plugin = entry.get("pluginId")?.as_str()?;
                Some((plugin.to_owned(), read_manifest(entry.get("clientFetch")?)?))
            })
            .collect();
        state.manifests = Some(manifests);
        state.manifests_at = at;
    });
}

/// Un ordre au moteur audio : la source d'un titre résolu par l'appareil passe en flux DIRECT quand
/// c'est sûr (`direct_source`), `direct` retiré sinon. Agent éteint : l'ordre part tel quel (l'hôte
/// qui n'a pas encore confié ses requêtes au cœur décide encore seul).
pub fn adopt_direct(context: &CoreContext, command: EngineCommand) -> EngineCommand {
    let known = context.read_state(|state: &ClientFetchState| {
        state
            .enabled
            .then(|| (state.direct_streams, state.manifests.clone().unwrap_or_default()))
    });
    let Some((direct_streams, manifests)) = known else {
        return command;
    };
    let now = context.now_ms() as f64;
    let adopt = |source: &Value, key: Option<&str>| {
        with_direct_source(
            source,
            key,
            direct_streams,
            |plugin| manifests.get(plugin).cloned(),
            now,
        )
    };
    match command {
        EngineCommand::Play {
            track,
            source,
            start_ms,
        } => {
            let source = adopt(&source, Some(track.key()));
            EngineCommand::Play {
                track,
                source,
                start_ms,
            }
        }
        EngineCommand::SetNext {
            track,
            source: Some(source),
            crossfade_ms,
        } => {
            let source = adopt(&source, track.as_ref().map(|track| track.key()));
            EngineCommand::SetNext {
                track,
                source: Some(source),
                crossfade_ms,
            }
        }
        EngineCommand::SwapSource { track_key, source } => {
            let source = adopt(&source, Some(&track_key));
            EngineCommand::SwapSource { track_key, source }
        }
        other => other,
    }
}

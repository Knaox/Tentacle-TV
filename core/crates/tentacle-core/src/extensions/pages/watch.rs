//! Les vues SURVEILLÉES — celles qui sont à l'écran. Le moteur les relit
//! seul : après le `refreshMs` que chaque réponse donne (au plus 10 s tant
//! qu'une arrivée avance à l'écran : `live.rs`), et dès que la
//! génération de leur extension change (sa route `generation`, relue toutes
//! les 10 s tant qu'une de ses vues est surveillée). Une vue relue qui n'a
//! pas changé ne dit rien ; une vue changée part en évènement (`viewUpdated`).
//! L'app arrête de surveiller une vue qui quitte l'écran (`viewUnwatch`).

use std::collections::BTreeMap;

use serde_json::Value;

use super::live::next_read_ms;
use super::registry::source_of;
use super::request::{ViewClientContext, open_view, read_generation, read_view};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::extensions::ExtensionsEvent;
use crate::extensions::views::ViewDocument;
use crate::host::TaskHandle;

/// La relecture de la génération d'une extension.
pub const GENERATION_PERIOD_MS: u64 = 10_000;
/// Au-delà, une nouvelle surveillance remplace la plus ancienne (une vue oubliée ne tourne pas pour toujours).
pub const MAX_WATCHED: usize = 8;
/// Le code d'une surveillance lâchée à la borne (`viewLost`).
pub const EVICTED: &str = "view_evicted";
/// Le code d'une relecture demandée pour une surveillance qui n'est plus (`viewLost`).
pub const NOT_WATCHED: &str = "view_not_watched";

struct Watch {
    plugin_id: String,
    path: String,
    state: BTreeMap<String, String>,
    client: ViewClientContext,
    last: Option<String>,
    timer: Option<TaskHandle>,
}

#[derive(Default)]
struct WatchState {
    next: u32,
    watches: BTreeMap<u32, Watch>,
    /// Par extension : la relecture de sa génération, et la dernière valeur vue.
    generations: BTreeMap<String, (TaskHandle, Option<Value>)>,
}

fn emit(context: &CoreContext, event: ExtensionsEvent) {
    context.events.emit(&Event::Extensions(event));
}

/// Ouvre une vue et la surveille ; rend son numéro et la vue lue.
pub async fn watch(
    context: &CoreContext,
    plugin_id: &str,
    path: &str,
    state: &BTreeMap<String, String>,
    client: &ViewClientContext,
) -> Result<(u32, ViewDocument), Refusal> {
    let view = open_view(context, plugin_id, path, state, client).await?;
    let (_, generation) = source_of(context, plugin_id, client.lang()).await?;
    let (handle, dropped) = context.with_state(|watches: &mut WatchState| {
        watches.next = watches.next.wrapping_add(1).max(1);
        let handle = watches.next;
        let dropped = (watches.watches.len() >= MAX_WATCHED)
            .then(|| watches.watches.keys().next().copied())
            .flatten();
        let entry = Watch {
            plugin_id: plugin_id.to_owned(),
            path: path.to_owned(),
            state: view.state.clone(),
            client: client.clone(),
            last: serde_json::to_string(&view).ok(),
            timer: None,
        };
        watches.watches.insert(handle, entry);
        (handle, dropped)
    });
    // Une surveillance lâchée à la borne le DIT à son volet (L-13) : sans quoi la vue restait affichée, figée, sans
    // que rien ne la relise jamais plus — le volet du dessus d'une pile se ré-abonne, un volet caché à son retour.
    if let Some(dropped) = dropped {
        unwatch(context, dropped);
        emit(
            context,
            ExtensionsEvent::ViewLost {
                handle: dropped,
                code: EVICTED.to_owned(),
            },
        );
    }
    schedule(context, handle, next_read_ms(&view));
    if let Some(route) = generation {
        follow_generation(context, plugin_id, &route);
    }
    Ok((handle, view))
}

/// Programme la relecture d'une vue surveillée (rien si la vue ne le demande pas).
fn schedule(context: &CoreContext, handle: u32, refresh_ms: Option<u32>) {
    let Some(delay) = refresh_ms else { return };
    let task_context = context.clone();
    let timer = context.timers.after(u64::from(delay), move || {
        let inner = task_context.clone();
        task_context
            .tasks
            .spawn(async move { reload(&inner, handle, false).await });
    });
    let replaced = context.with_state(|watches: &mut WatchState| match watches.watches.get_mut(&handle) {
        Some(watch) => watch.timer.replace(timer),
        None => Some(timer),
    });
    if let Some(previous) = replaced {
        previous.cancel();
    }
}

/// Relit une vue surveillée ; dit ce qui a changé, puis reprogramme. `fresh` : la relecture suit
/// un geste de l'utilisateur (jamais une relecture de fond).
pub async fn reload(context: &CoreContext, handle: u32, fresh: bool) {
    let Some((plugin_id, path, state, client)) = context.read_state(|watches: &WatchState| {
        watches.watches.get(&handle).map(|watch| {
            (
                watch.plugin_id.clone(),
                watch.path.clone(),
                watch.state.clone(),
                watch.client.clone(),
            )
        })
    }) else {
        // Une relecture demandée pour une surveillance qui n'est plus : le volet l'apprend (il se ré-abonne) au lieu
        // de croire, pour toujours, sa vue relue.
        emit(
            context,
            ExtensionsEvent::ViewLost {
                handle,
                code: NOT_WATCHED.to_owned(),
            },
        );
        return;
    };
    match read_view(context, &plugin_id, &path, &state, &client, fresh).await {
        Ok(view) => {
            let text = serde_json::to_string(&view).ok();
            let changed = context.with_state(|watches: &mut WatchState| match watches.watches.get_mut(&handle) {
                Some(watch) if watch.last != text => {
                    watch.last = text;
                    Some(true)
                }
                Some(_) => Some(false),
                None => None,
            });
            match changed {
                Some(true) => emit(
                    context,
                    ExtensionsEvent::ViewUpdated {
                        handle,
                        view: Box::new(view.clone()),
                    },
                ),
                Some(false) => {}
                None => return,
            }
            schedule(context, handle, next_read_ms(&view));
        }
        Err(Refusal(code)) => emit(
            context,
            ExtensionsEvent::ViewLost {
                handle,
                code: code.to_owned(),
            },
        ),
    }
}

/// Change l'état d'une vue surveillée (onglet, filtre, période) et la relit aussitôt.
pub async fn restate(
    context: &CoreContext,
    handle: u32,
    state: BTreeMap<String, String>,
) -> Result<ViewDocument, Refusal> {
    let found = context.read_state(|watches: &WatchState| {
        watches
            .watches
            .get(&handle)
            .map(|watch| (watch.plugin_id.clone(), watch.path.clone(), watch.client.clone()))
    });
    let (plugin_id, path, client) = found.ok_or(Refusal("view_not_watched"))?;
    let view = open_view(context, &plugin_id, &path, &state, &client).await?;
    context.with_state(|watches: &mut WatchState| {
        if let Some(watch) = watches.watches.get_mut(&handle) {
            watch.state = view.state.clone();
            watch.last = serde_json::to_string(&view).ok();
        }
    });
    schedule(context, handle, next_read_ms(&view));
    Ok(view)
}

/// Arrête de surveiller une vue ; la dernière vue d'une extension arrête aussi sa génération.
pub fn unwatch(context: &CoreContext, handle: u32) {
    let stopped = context.with_state(|watches: &mut WatchState| {
        let watch = watches.watches.remove(&handle)?;
        let still = watches.watches.values().any(|other| other.plugin_id == watch.plugin_id);
        let generation = (!still).then(|| watches.generations.remove(&watch.plugin_id)).flatten();
        Some((watch.timer, generation.map(|(task, _)| task)))
    });
    if let Some((timer, generation)) = stopped {
        timer.into_iter().chain(generation).for_each(|task| task.cancel());
    }
}

/// Relit la génération d'une extension toutes les 10 s ; un changement relit toutes ses vues surveillées.
fn follow_generation(context: &CoreContext, plugin_id: &str, route: &str) {
    if context.read_state(|watches: &WatchState| watches.generations.contains_key(plugin_id)) {
        return;
    }
    let (task_context, plugin, route) = (context.clone(), plugin_id.to_owned(), route.to_owned());
    let task = context.timers.every(GENERATION_PERIOD_MS, move || {
        let (inner, plugin, route) = (task_context.clone(), plugin.clone(), route.clone());
        task_context
            .tasks
            .spawn(async move { check_generation(&inner, &plugin, &route).await });
    });
    context.with_state(|watches: &mut WatchState| watches.generations.insert(plugin_id.to_owned(), (task, None)));
}

async fn check_generation(context: &CoreContext, plugin_id: &str, route: &str) {
    let Some(generation) = read_generation(context, plugin_id, route).await else {
        return;
    };
    let handles = context.with_state(|watches: &mut WatchState| {
        let entry = watches.generations.get_mut(plugin_id)?;
        let changed = entry.1.as_ref().is_some_and(|last| *last != generation);
        entry.1 = Some(generation);
        changed.then(|| {
            watches
                .watches
                .iter()
                .filter(|(_, watch)| watch.plugin_id == plugin_id)
                .map(|(handle, _)| *handle)
                .collect::<Vec<_>>()
        })
    });
    for handle in handles.unwrap_or_default() {
        reload(context, handle, false).await;
    }
}

/// Oublie toutes les surveillances (changement de session).
pub fn forget_all(context: &CoreContext) {
    let handles: Vec<u32> = context.read_state(|watches: &WatchState| watches.watches.keys().copied().collect());
    for handle in handles {
        unwatch(context, handle);
    }
}

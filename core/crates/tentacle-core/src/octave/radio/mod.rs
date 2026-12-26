//! LA RADIO D'UNE RECHERCHE — portage de `searchRadio.ts` : la suite d'un titre touché dans les résultats est sa radio, pas
//! les autres résultats (homonymes, reprises, versions piano). Demandée APRÈS son premier son, jamais avant : rien ne
//! dispute au titre touché son ouverture. Un album, une playlist, un artiste gardent leur liste.
//!
//! Elle est SANS FIN : quand il ne reste plus que `REFILL_AT` titres à venir, sa page suivante s'ajoute au bout. Une
//! demande à la fois ; une panne, ou une page sans titre nouveau, attend le titre suivant, et `MISSES_MAX` d'affilée
//! l'arrêtent. Sans radio (pas d'extension, échec, liste vide) : la file d'avant, telle quelle.

use serde_json::Value;

use super::continuation::run::tracks_of;
use super::extension::{gestures, music_extension};
use super::player::actions::queue_gesture;
use super::player::shell::act;
use super::queue::{QueueGesture, current_item, upcoming};
use super::state::OctaveState;
use crate::context::CoreContext;

const REFILL_AT: usize = 5;
const MISSES_MAX: u32 = 3;

/// Ce que la radio retient d'un geste à l'autre.
#[derive(Default)]
pub struct RadioState {
    /// L'entrée dont la radio a déjà été demandée.
    asked: Option<String>,
    run: Option<Run>,
}

/// La radio en cours.
struct Run {
    context_id: String,
    plugin_id: String,
    external_id: String,
    /// Le jeton de sa page suivante ; `None` : finie.
    cursor: Option<String>,
    in_flight: bool,
    misses: u32,
    /// Après un échec : rien ne repart tant que ce titre reste le courant.
    wait_uid: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Step {
    Start {
        uid: String,
        track_key: String,
        plugin_id: String,
        external_id: String,
    },
    Refill {
        context_id: String,
        plugin_id: String,
        external_id: String,
        cursor: String,
    },
}

/// Ce qu'il y a à demander maintenant, et la demande notée.
fn next_step(octave: &mut OctaveState) -> Option<Step> {
    let item = current_item(&octave.queue);
    let context_id = octave.queue.context_id.as_deref().unwrap_or("");
    if let Some(item) = item
        && octave.player.snapshot.phase == "playing"
        && context_id.starts_with("search:")
        && octave.radio.asked.as_ref() != Some(&item.uid)
        && let Some(external) = item.track.field("external").filter(|external| !external.is_null())
        && let (Some(plugin_id), Some(external_id)) = (external["pluginId"].as_str(), external["id"].as_str())
    {
        let step = Step::Start {
            uid: item.uid.clone(),
            track_key: item.track.key().to_owned(),
            plugin_id: plugin_id.to_owned(),
            external_id: external_id.to_owned(),
        };
        octave.radio.asked = Some(item.uid.clone());
        return Some(step);
    }
    let run = octave.radio.run.as_mut()?;
    if run.context_id != context_id {
        octave.radio.run = None;
        return None;
    }
    let waiting = item.is_some_and(|item| run.wait_uid.as_ref() == Some(&item.uid));
    if run.in_flight || waiting || upcoming(&octave.queue).len() > REFILL_AT {
        return None;
    }
    let cursor = run.cursor.clone()?;
    run.in_flight = true;
    Some(Step::Refill {
        context_id: run.context_id.clone(),
        plugin_id: run.plugin_id.clone(),
        external_id: run.external_id.clone(),
        cursor,
    })
}

/// Après tout geste qui a touché la file ou le lecteur.
pub(super) fn settle(context: &CoreContext) {
    let Some(step) = context.with_state(next_step) else {
        return;
    };
    let task = context.clone();
    context.tasks.spawn(async move {
        match step {
            Step::Start {
                uid,
                track_key,
                plugin_id,
                external_id,
            } => start(&task, uid, format!("radio:{track_key}"), plugin_id, external_id).await,
            Step::Refill {
                context_id,
                plugin_id,
                external_id,
                cursor,
            } => refill(&task, context_id, plugin_id, external_id, cursor).await,
        }
    });
}

/// Une page de la radio, si c'est bien CETTE extension qui sert la musique.
async fn page(context: &CoreContext, plugin_id: &str, external_id: &str, cursor: Option<&str>) -> Value {
    match music_extension(context).await {
        Some(provider) if provider.owns(Some(plugin_id)) => {
            gestures::radio_page(context, &provider, external_id, cursor).await
        }
        _ => Value::Null,
    }
}

fn cursor_of(page: &Value) -> Option<String> {
    page["cursor"].as_str().map(str::to_owned)
}

async fn start(context: &CoreContext, uid: String, context_id: String, plugin_id: String, external_id: String) {
    let page = page(context, &plugin_id, &external_id, None).await;
    let tracks = tracks_of(&page);
    if tracks.is_empty() {
        return;
    }
    act(context, |octave, fx, now_ms, draw| {
        let gesture = QueueGesture::FollowWith {
            uid,
            tracks,
            context_id: context_id.clone(),
        };
        queue_gesture(octave, fx, &gesture, draw, now_ms);
        // Le titre n'est plus le courant : sa suite ne vaut plus.
        if octave.queue.context_id.as_ref() != Some(&context_id) {
            return;
        }
        octave.radio.run = Some(Run {
            context_id,
            plugin_id,
            external_id,
            cursor: cursor_of(&page),
            in_flight: false,
            misses: 0,
            wait_uid: None,
        });
    });
}

async fn refill(context: &CoreContext, context_id: String, plugin_id: String, external_id: String, cursor: String) {
    let page = page(context, &plugin_id, &external_id, Some(&cursor)).await;
    let tracks = tracks_of(&page);
    act(context, |octave, fx, now_ms, draw| {
        if octave.radio.run.as_ref().is_none_or(|run| run.context_id != context_id) {
            return;
        }
        let gesture = QueueGesture::ExtendWith { context_id, tracks };
        let added = queue_gesture(octave, fx, &gesture, draw, now_ms);
        let current = current_item(&octave.queue).map(|item| item.uid.clone());
        let Some(run) = octave.radio.run.as_mut() else { return };
        run.in_flight = false;
        if added > 0 {
            (run.misses, run.wait_uid, run.cursor) = (0, None, cursor_of(&page));
            return;
        }
        // Une panne garde son jeton ; une page qui ne redit que des titres connus passe à la suivante.
        run.misses += 1;
        run.wait_uid = current;
        if run.misses >= MISSES_MAX {
            run.cursor = None;
        } else if !page.is_null() {
            run.cursor = cursor_of(&page);
        }
    });
}

#[cfg(test)]
mod tests;

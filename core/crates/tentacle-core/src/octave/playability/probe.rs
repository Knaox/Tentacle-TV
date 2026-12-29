//! LE SONDAGE — à l'affichage d'une liste, ses titres dont on ne sait pas encore s'ils se lisent sont demandés à l'extension
//! (route `playability` de son manifeste ; sans elle, rien ne part). `octave/playability.ts` d'api-client, au moteur : ce
//! qu'il apprend vaut pour toutes les listes (`octave.playabilityLearned`) ET pour la file, qui saute un titre illisible.
//!
//! - vingt titres au plus (ce que l'œil voit d'abord), une fois par titre toutes listes confondues ;
//! - l'extension peut répondre « réessaie dans » : seuls les titres encore inconnus repartent, trois tours au plus ;
//! - un titre déjà su, gardé sur l'appareil ou en cours de sondage n'est pas redemandé.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::PlayabilityPatch;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::extension::{MusicProvider, music_extension, requests};
use crate::octave::keys::{ParsedTrackKey, external_track_key, parse_track_key};
use crate::octave::player::Effect;
use crate::octave::player::shell::act;
use crate::octave::player::start::schedule_next;
use crate::octave::state::OctaveState;

/// Les titres de tête d'une liste.
pub const HEAD: usize = 20;
const WAIT_MS: u32 = 2_000;
const ROUNDS: usize = 3;
/// Un « réessaie dans » de l'extension, borné.
const RETRY_CAP_MS: f64 = 10_000.0;
/// Les raisons de son contrat ; une autre vaut « aucune source ».
const REASONS: [&str; 7] = [
    "unavailable",
    "region",
    "premium",
    "members",
    "age",
    "noStream",
    "preview",
];

/// Les clés en cours de sondage, toutes listes confondues.
#[derive(Default)]
struct Probing(HashSet<String>);

/// La réponse, lue prudemment : une valeur inconnue de ce moteur est ignorée. PUR.
pub fn read_states(raw: &Value, plugin_id: &str) -> (Vec<(String, PlayabilityPatch)>, Option<f64>) {
    let states = raw["states"].as_object().into_iter().flatten();
    let states = states
        .filter_map(|(id, state)| {
            let playable = state["playable"]
                .as_str()
                .filter(|playable| matches!(*playable, "yes" | "no" | "unknown"))?;
            let reason = (playable == "no").then(|| {
                let said = state["reason"].as_str().filter(|reason| REASONS.contains(reason));
                said.unwrap_or("noStream").to_owned()
            });
            let patch = PlayabilityPatch {
                playable: playable.to_owned(),
                reason,
            };
            Some((external_track_key(plugin_id, id), patch))
        })
        .collect();
    let retry = raw["retryAfterMs"].as_f64().filter(|ms| ms.is_finite() && *ms >= 0.0);
    (states, retry.map(|ms| ms.min(RETRY_CAP_MS)))
}

/// Des états appris : gardés, dits aux listes, et connus de la file.
pub(crate) fn learn(context: &CoreContext, states: Vec<(String, PlayabilityPatch)>) -> Vec<String> {
    act(context, |octave, fx, now_ms, _| {
        let changed = octave.book.announce(states);
        let refused = |key: &str| {
            changed
                .iter()
                .any(|(told, patch)| told == key && patch.playable == "no")
        };
        let mut waiting = octave.queue.items.iter().filter(|item| refused(item.track.key()));
        if waiting.any(|item| octave.player.next_uid.as_deref() == Some(item.uid.as_str())) {
            // Le titre préparé d'avance ne se lit pas : le suivant est un autre.
            octave.revision += 1;
            schedule_next(octave, fx, now_ms);
        } else if octave.queue.items.iter().any(|item| refused(item.track.key())) {
            // Ses rangées de la file se grisent.
            octave.revision += 1;
        }
        let keys: Vec<String> = changed.into_iter().map(|(key, _)| key).collect();
        if !keys.is_empty() {
            fx.push(Effect::Learned(keys.clone()));
        }
        keys
    })
}

/// Les identifiants de cette extension qu'il reste à demander.
fn unknown(context: &CoreContext, plugin_id: &str, keys: &[String]) -> Vec<(String, String)> {
    context.read_state(|octave: &OctaveState| {
        keys.iter()
            .filter(|key| octave.book.learned(key).is_none() && !octave.book.is_kept(key))
            .filter_map(|key| match parse_track_key(key)? {
                ParsedTrackKey::External { r#ref } if r#ref.plugin_id == plugin_id => Some((key.clone(), r#ref.id)),
                _ => None,
            })
            .collect()
    })
}

/// Un tour ; ce qu'il apprend se dit aussitôt. `None` : fini (ou l'extension n'a pas répondu).
async fn round(context: &CoreContext, provider: &MusicProvider, path: &str, ids: &[String]) -> Option<f64> {
    let body = json!({ "ids": ids, "waitMs": WAIT_MS });
    let raw = requests::call(context, HttpMethod::Post, path, &[], Some(&body))
        .await
        .ok()?;
    let (states, retry) = read_states(&raw, &provider.plugin_id);
    learn(context, states);
    retry
}

async fn run(context: &CoreContext, keys: Vec<String>) {
    let Some(provider) = music_extension(context).await else {
        return;
    };
    let Some(path) = provider.route("playability") else {
        return;
    };
    let mut waiting = unknown(context, &provider.plugin_id, &keys);
    context.with_state(|probing: &mut Probing| waiting.retain(|(key, _)| probing.0.insert(key.clone())));
    let mine: Vec<String> = waiting.iter().map(|(key, _)| key.clone()).collect();
    for _ in 0..ROUNDS {
        if waiting.is_empty() {
            break;
        }
        let ids: Vec<String> = waiting.iter().map(|(_, id)| id.clone()).collect();
        let Some(wait) = round(context, &provider, &path, &ids).await else {
            break;
        };
        context.timers.wait(wait as u64).await;
        waiting = unknown(context, &provider.plugin_id, &mine);
    }
    context.with_state(|probing: &mut Probing| probing.0.retain(|key| !mine.contains(key)));
}

/// Une liste s'affiche : les clés de ses rangées pas encore sues, dans son ordre. N'attend rien ; ce qui s'apprend se dit.
pub fn probe(context: &CoreContext, mut keys: Vec<String>) {
    keys.truncate(HEAD);
    if keys.is_empty() || crate::connectivity::offline_now(context) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move { run(&task, keys).await });
}

#[cfg(test)]
#[path = "probe_tests.rs"]
mod tests;

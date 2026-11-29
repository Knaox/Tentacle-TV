//! Les adresses AFFICHABLES des images qu'une extension sert elle-même (`ViewImage.auth`) : le
//! moteur les rend absolues, le jeton du compte vers le serveur de la session seulement
//! (`viewImages`). Une adresse inconnue est demandée — par LOTS, toutes celles d'une image en une
//! demande — puis gardée ; les vues se redessinent alors. Aucune adresse n'est composée ici.
//!
//! Une réponse d'une séance PRÉCÉDENTE (changer de compte pendant qu'un lot volait) est jetée :
//! son jeton ne vaut plus. Un lot refusé est redemandé (délai qui double, 30 s au plus).
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_gpui_kit::engine;

use crate::ask;

const RETRY_FIRST: Duration = Duration::from_millis(500);
const RETRY_MAX: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Sources {
    known: HashMap<String, String>,
    pending: HashSet<String>,
    in_flight: HashSet<String>,
    scheduled: bool,
    generation: u64,
    failures: u32,
}

impl Global for Sources {}

/// Ce que les vues observent : des adresses sont arrivées.
pub struct Arrived;

struct Tick(Entity<Arrived>);

impl Global for Tick {}

fn tick(cx: &mut App) -> Entity<Arrived> {
    if let Some(tick) = cx.try_global::<Tick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| Arrived);
    cx.set_global(Tick(tick.clone()));
    tick
}

/// La vue se redessine quand des adresses d'images arrivent.
pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, |_, _, cx| cx.notify())
}

/// L'adresse affichable de ce chemin du serveur, si elle est déjà connue ; sinon elle est demandée.
pub fn resolve(url: &str, cx: &mut App) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    let sources = cx.default_global::<Sources>();
    if let Some(shown) = sources.known.get(url) {
        return Some(shown.clone());
    }
    if !sources.in_flight.contains(url) && sources.pending.insert(url.to_owned()) && !sources.scheduled {
        sources.scheduled = true;
        cx.defer(flush);
    }
    None
}

/// La session change : les adresses gardées ne valent plus (autre serveur, autre jeton).
pub fn forget(cx: &mut App) {
    let sources = cx.default_global::<Sources>();
    let generation = sources.generation + 1;
    *sources = Sources {
        generation,
        ..Sources::default()
    };
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

fn backoff(failures: u32) -> Duration {
    let factor = 1u32 << failures.saturating_sub(1).min(8);
    (RETRY_FIRST * factor).min(RETRY_MAX)
}

/// Envoie le lot en attente.
fn flush(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let sources = cx.default_global::<Sources>();
    sources.scheduled = false;
    let urls: Vec<String> = sources.pending.drain().collect();
    if urls.is_empty() {
        return;
    }
    sources.in_flight.extend(urls.iter().cloned());
    let generation = sources.generation;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let answer = ask::images(&client, urls.clone()).await;
        let retry = cx.update(|cx| settle(cx, generation, &urls, answer.ok()));
        if let Some(delay) = retry {
            cx.background_executor().timer(delay).await;
            cx.update(|cx| {
                let sources = cx.default_global::<Sources>();
                if sources.generation == generation && !sources.scheduled {
                    sources.scheduled = true;
                    flush(cx);
                }
            });
        }
    })
    .detach();
}

/// Range une réponse ; rend le délai d'un nouvel essai si le lot a été refusé.
fn settle(cx: &mut App, generation: u64, urls: &[String], shown: Option<Vec<String>>) -> Option<Duration> {
    let sources = cx.default_global::<Sources>();
    if sources.generation != generation {
        return None;
    }
    for url in urls {
        sources.in_flight.remove(url);
    }
    let retry = match shown {
        Some(shown) if shown.len() == urls.len() => {
            sources.failures = 0;
            for (url, shown) in urls.iter().zip(shown) {
                sources.known.insert(url.clone(), shown);
            }
            None
        }
        _ => {
            sources.failures += 1;
            sources.pending.extend(urls.iter().cloned());
            Some(backoff(sources.failures))
        }
    };
    if retry.is_none() {
        let tick = tick(cx);
        cx.notify(tick.entity_id());
    }
    retry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_batch_waits_longer_each_time_and_never_past_thirty_seconds() {
        assert_eq!(backoff(1), Duration::from_millis(500));
        assert_eq!(backoff(2), Duration::from_secs(1));
        assert_eq!(backoff(4), Duration::from_secs(4));
        assert_eq!(backoff(20), RETRY_MAX);
    }
}

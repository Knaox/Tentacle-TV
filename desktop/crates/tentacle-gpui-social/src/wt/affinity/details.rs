//! Le titre dans la langue et la durée (ou les saisons) d'une carte (`useSwipeCardDetails` dans
//! `AffinityDeckView.tsx`) : demandés au moteur (`discovery.refineDetails`) pour la carte du dessus
//! ET la suivante — promue en tête, son texte ne se recompose pas sous les yeux —, une fois par
//! carte, puis posés sur la carte (`title`, `runtimeMinutes`, `seasons`) avant le dessin.
use std::collections::{HashMap, HashSet};

use gpui::Context;
use serde_json::Value;
use tentacle_client::{DiscoveryAnswer, DiscoveryIntent, RefineAnswer, RefineIntent, SwipeMediaType};
use tentacle_gpui_kit::{engine, i18n};

use super::Affinity;

/// Ce qui est connu, et ce qui est déjà demandé (une fois par carte et par langue).
#[derive(Default)]
pub(super) struct Details {
    known: HashMap<String, Value>,
    asked: HashSet<String>,
}

fn key_of(card: &Value) -> Option<String> {
    let key = card.get("key").and_then(Value::as_str)?;
    Some(format!("{key}|{}", i18n::current_lang().code()))
}

/// La carte habillée de ses détails : le titre localisé s'il y en a un, la durée, les saisons.
fn apply(card: &mut Value, details: &Value) {
    let Some(card) = card.as_object_mut() else {
        return;
    };
    if let Some(title) = details
        .get("title")
        .and_then(Value::as_str)
        .filter(|title| !title.is_empty())
    {
        card.insert("title".to_owned(), Value::from(title));
    }
    for field in ["runtimeMinutes", "seasons"] {
        if let Some(value) = details
            .get(field)
            .filter(|value| value.as_f64().is_some_and(|n| n > 0.0))
        {
            card.insert(field.to_owned(), value.clone());
        }
    }
}

impl Affinity {
    /// Habille les deux premières cartes de la vue ; demande les détails qui manquent.
    pub(super) fn dress(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.as_mut() else {
            return;
        };
        let mut missing = Vec::new();
        for card in view.deck.cards.iter_mut().take(2) {
            let Some(key) = key_of(card) else {
                continue;
            };
            if let Some(details) = self.details.known.get(&key) {
                apply(card, details);
            } else if self.details.asked.insert(key.clone()) {
                missing.push((key, card.clone()));
            }
        }
        for (key, card) in missing {
            let Some(intent) = intent_of(&card) else {
                continue;
            };
            let client = engine::client(cx);
            cx.spawn(async move |affinity, cx| {
                let details = match client.ask(DiscoveryIntent::Refine(intent)).await {
                    Ok(DiscoveryAnswer::Refine(RefineAnswer::RefineDetails(details))) => details,
                    _ => return,
                };
                let _ = affinity.update(cx, |affinity, cx| {
                    affinity.details.known.insert(key, details);
                    affinity.dress(cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }
}

fn intent_of(card: &Value) -> Option<RefineIntent> {
    let media_type = match card.get("mediaType").and_then(Value::as_str)? {
        "movie" => SwipeMediaType::Movie,
        _ => SwipeMediaType::Tv,
    };
    Some(RefineIntent::RefineDetails {
        media_type,
        tmdb_id: card.get("tmdbId").and_then(Value::as_f64)?,
        lang: i18n::current_lang().code().to_owned(),
        item_id: card.get("jellyfinItemId").and_then(Value::as_str).map(str::to_owned),
    })
}

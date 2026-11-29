//! « AFFINER » EN DIRECT (C-31, demande de Damien du 15/11) — sans serveur Tentacle ni TMDB, le
//! cœur tire la pile de la bibliothèque Jellyfin, avec le jeton du compte :
//! - la pile : des titres de la bibliothèque (films, séries) que le compte n'a ni vus ni aimés,
//!   qui portent leur identité TMDB (la clé de la carte : « movie:603 »), au hasard, sans ce qui
//!   a déjà été jugé, écarté ou montré dans la séance ;
//! - « j'aime » et « coup de cœur » = le CŒUR de Jellyfin (comme avec un serveur : le like
//!   d'Affiner EST le favori) ; « pas pour moi » = « Ne plus me proposer » (le document du compte
//!   que le « Pour vous » direct lit déjà) ; « passer » ne change rien ;
//! - les verdicts sont gardés dans un document des PRÉFÉRENCES DU COMPTE (`tentacle.refine-verdicts`,
//!   chez Jellyfin) : les compteurs, l'annulation, et la pile qui ne les resert pas suivent le
//!   compte sur ses appareils. Le goût appris : les favoris, que « Pour vous » en direct prend
//!   pour graines.
//!
//! Ce que Jellyfin ne sait pas donner : les titres HORS bibliothèque (la pile n'en a pas) et le
//! verso hors bibliothèque ; l'écran le dit (`libraryOnly: true`) — JAMAIS par « pas de clé TMDB »
//! (`tmdbConfigured` reste vrai : aucune clé n'est en cause en connexion directe, F-22).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::deck::{SwipeCounts, SwipeVerdict};
use crate::discovery::reco_direct::{is_played, library_title_key};
use crate::extensions::titles::title_key;
use crate::jellyfin::models::MediaItem;

/// Au plus autant de verdicts gardés (les plus anciens s'en vont d'abord).
pub const VERDICTS_MAX: usize = 1_000;

/// Les verdicts du document (`{ "verdicts": [{ "key", "verdict" }] }`), dans l'ordre où ils
/// sont posés ; une entrée illisible est passée.
pub fn read_verdicts(document: Option<&Value>) -> Vec<(String, SwipeVerdict)> {
    let Some(Value::Array(list)) = document.and_then(|value| value.get("verdicts")) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|entry| {
            let key = entry.get("key")?.as_str()?.to_owned();
            Some((key, serde_json::from_value(entry.get("verdict")?.clone()).ok()?))
        })
        .collect()
}

/// Le document après un verdict (`Some`) ou son annulation (`None`) : la clé en dernier, borné.
pub fn with_verdict(verdicts: &[(String, SwipeVerdict)], key: &str, verdict: Option<SwipeVerdict>) -> Value {
    let mut kept: Vec<(String, SwipeVerdict)> = verdicts.iter().filter(|(seen, _)| seen != key).cloned().collect();
    if let Some(verdict) = verdict {
        kept.push((key.to_owned(), verdict));
    }
    let skip = kept.len().saturating_sub(VERDICTS_MAX);
    let list: Vec<Value> = kept
        .into_iter()
        .skip(skip)
        .map(|(key, verdict)| json!({ "key": key, "verdict": verdict }))
        .collect();
    json!({ "verdicts": list })
}

/// Les compteurs de la séance : les verdicts gardés, par sorte.
pub fn tally(verdicts: &[(String, SwipeVerdict)]) -> SwipeCounts {
    let mut counts = SwipeCounts::default();
    for (_, verdict) in verdicts {
        let slot = match verdict {
            SwipeVerdict::Like => &mut counts.like,
            SwipeVerdict::Superlike => &mut counts.superlike,
            SwipeVerdict::Dislike => &mut counts.dislike,
            SwipeVerdict::Skip => &mut counts.skip,
        };
        *slot += 1.0;
    }
    counts
}

/// La carte d'un titre de la bibliothèque (le contrat `SwipeCard` du serveur) ; rien sans
/// identité TMDB (la clé d'une carte en dépend).
pub fn direct_card(item: &MediaItem) -> Option<Value> {
    let (media_type, tmdb_id) = library_title_key(item)?;
    Some(json!({
        "key": title_key(media_type, tmdb_id),
        "mediaType": media_type.as_str(),
        "tmdbId": tmdb_id,
        "title": item.name,
        "year": item.production_year,
        "genres": item.genres.clone().unwrap_or_default(),
        "voteAverage": item.community_rating,
        "posterPath": Value::Null,
        "backdropPath": Value::Null,
        "jellyfinItemId": item.id,
        "source": "taste",
        "reason": Value::Null,
    }))
}

/// La pile : les titres ni vus ni aimés, sans ce qui est jugé, écarté ou déjà dans la séance.
pub fn direct_deck(
    items: &[MediaItem],
    judged: &[(String, SwipeVerdict)],
    dismissed: &[String],
    exclude: &[String],
    limit: usize,
) -> Vec<Value> {
    let known: BTreeMap<&str, ()> = judged
        .iter()
        .map(|(key, _)| key.as_str())
        .chain(dismissed.iter().map(String::as_str))
        .chain(exclude.iter().map(String::as_str))
        .map(|key| (key, ()))
        .collect();
    items
        .iter()
        .filter(|item| !is_played(item) && item.user_data.as_ref().and_then(|data| data.is_favorite) != Some(true))
        .filter_map(direct_card)
        .filter(|card| !known.contains_key(card["key"].as_str().unwrap_or_default()))
        .take(limit)
        .collect()
}

/// Le verso d'un titre de la bibliothèque (`SwipeCardDetails`).
pub fn direct_details(item: &MediaItem) -> Value {
    let minutes = item
        .run_time_ticks
        .filter(|ticks| *ticks > 0 && item.r#type != "Series")
        .map(|ticks| (ticks as f64 / 600_000_000.0).round());
    let seasons = (item.r#type == "Series")
        .then_some(item.child_count)
        .flatten()
        .filter(|count| *count > 0);
    json!({
        "title": item.name,
        "overview": item.overview,
        "runtimeMinutes": minutes,
        "seasons": seasons,
    })
}

#[cfg(test)]
#[path = "direct_tests.rs"]
mod tests;

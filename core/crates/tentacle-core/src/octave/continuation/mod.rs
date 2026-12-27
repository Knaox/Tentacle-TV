//! La LECTURE CONTINUE (M-17, vague 4M ; contrat de l'axe 7, `musicSuggestions.ts` § 1.2) — PURE : quand la file
//! arrive à sa fin, répétition coupée, le serveur propose des titres que la file n'a pas, qui s'enfilent au bout,
//! MARQUÉS « suggéré » ; à l'approche de leur fin, d'autres. La file ne se termine plus.
//!
//! - On demande dès qu'il reste AU PLUS UN titre lisible après le courant (la première fois comme les suivantes).
//! - Répétition (`all`, `one`) : jamais. Aléatoire : sans effet (la règle s'applique à la file mélangée).
//! - `exclude` : toute la file et tout ce qui a été suggéré dans la séance — jamais un doublon.
//! - `seeds` : les titres NON suggérés de la file, les plus récents en dernier (50) ; sans eux, ce qui a été joué.
//! - Une réponse vide ou un échec : on ne redemande pas pour la même fin de file (pas de boucle de réessais) ; un
//!   geste qui change la fin de la file (lecture relancée, titre ajouté) rouvre la demande.
//!
//! La tâche qui appelle le serveur et pose la réponse : `run.rs` ; le mode de répétition retenu : `play_modes.rs`.
//!
//! S1205 — ces suggestions se VOIENT : la page d'une playlist les montre sous son dernier titre (`page.rs`,
//! `page_run.rs`), par lots de cinq (`tail.rs`), et ce sont elles que la file lit ensuite.

pub mod enrich;
pub mod page;
pub mod page_run;
pub mod play_modes;
pub mod run;
pub mod tail;

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::playability::{PlayabilityBook, is_track_unavailable};
use super::queue::{QueueState, QueueUids, RepeatMode, wrap_tracks};
use super::track::TrackRef;

/// Combien de titres par demande (`SUGGESTION_BATCH` du contrat).
pub const SUGGESTION_BATCH: usize = 5;
/// Au plus autant de graines (le serveur garde les 50 dernières).
pub(super) const MAX_SEEDS: usize = 50;
/// Au plus autant d'exclusions (le serveur garde les 2 000 dernières).
pub(super) const MAX_EXCLUDE: usize = 2_000;
/// Le réglage « Lecture continue » de l'appareil : absent = allumée, `"0"` = coupée (même clé que web et mobile).
pub const CONTINUOUS_KEY: &str = "tentacle_octave_continuous";

/// Ce que la séance retient de la lecture continue.
#[derive(Clone, Debug, Default)]
pub struct ContinuationState {
    /// Toutes les clés suggérées depuis le lancement (jouées, passées ou retirées) : à ne plus proposer.
    pub offered: Vec<String>,
    /// Une demande est partie : une seule à la fois.
    pub in_flight: bool,
    /// La dernière entrée de la file quand une demande n'a rien rendu : pas d'autre demande pour cette fin-là.
    pub dry_at: Option<String>,
    /// `music:enrich` est écouté (une fois par cœur).
    pub listening: bool,
    /// Les ARRIVÉES de suggestions dans la file, dans l'ordre : les `uid` de chaque lot (S1205).
    pub lots: Vec<Vec<String>>,
    /// Le lot de la page de chaque playlist vue dans la séance : celui qu'elle a demandé, puis le dernier que
    /// la file de cette playlist a montré (S1205).
    pub pages: HashMap<String, page::PageLot>,
    /// Change avec le compte : une suite demandée par le précédent n'entre pas dans la file.
    pub account: u64,
}

impl ContinuationState {
    /// Un autre compte : ce qui a été suggéré au précédent ne compte plus.
    pub fn forget_account(&mut self) {
        *self = Self {
            listening: self.listening,
            account: self.account + 1,
            ..Self::default()
        };
    }
}

/// Ce qui ne se lit pas dans la file : le réglage, la capacité du serveur, le réseau.
#[derive(Clone, Copy, Debug)]
pub struct Conditions {
    pub enabled: bool,
    pub capability: bool,
    pub online: bool,
}

/// Le corps de `POST /api/music/suggestions` (`MusicSuggestionsRequest`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionsRequest {
    pub seeds: Vec<String>,
    pub exclude: Vec<String>,
    pub count: usize,
    pub playlist_id: Option<String>,
}

/// Combien de titres LISIBLES restent après le courant.
fn remaining(q: &QueueState, book: &PlayabilityBook) -> usize {
    let start = usize::try_from(q.cursor + 1).unwrap_or(usize::MAX);
    q.items
        .iter()
        .skip(start)
        .filter(|item| !is_track_unavailable(&item.track, book))
        .count()
}

/// Les `max` dernières clés d'une suite, sans doublon (la DERNIÈRE occurrence compte), dans l'ordre.
pub(super) fn last_unique<'a>(keys: impl DoubleEndedIterator<Item = &'a str>, max: usize) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = keys
        .rev()
        .filter(|key| seen.insert(*key))
        .take(max)
        .map(str::to_owned)
        .collect();
    out.reverse();
    out
}

/// Faut-il demander la suite de la file, et quoi ? `None` : rien à demander maintenant. PUR.
pub fn due(
    q: &QueueState,
    state: &ContinuationState,
    when: Conditions,
    book: &PlayabilityBook,
) -> Option<SuggestionsRequest> {
    if !(when.enabled && when.capability && when.online) || q.repeat != RepeatMode::Off || state.in_flight {
        return None;
    }
    if q.cursor < 0 || remaining(q, book) > 1 {
        return None;
    }
    // La page de cette playlist a sa demande en vol : sa réponse sera le lot de la file (une seule vérité).
    let page = tail::playlist_of(q).and_then(|id| state.pages.get(id));
    if page.is_some_and(|page| page.in_flight) {
        return None;
    }
    let last = q.items.last().map(|item| item.uid.as_str());
    if last.is_some() && state.dry_at.as_deref() == last {
        return None;
    }
    Some(request_of(q, state))
}

/// La demande pour cette file (`due` a dit oui). PUR.
pub fn request_of(q: &QueueState, state: &ContinuationState) -> SuggestionsRequest {
    let originals = q
        .items
        .iter()
        .filter(|item| !item.suggested)
        .map(|item| item.track.key());
    let mut seeds = last_unique(originals, MAX_SEEDS);
    if seeds.is_empty() {
        // Une file faite seulement de suggestions : ce qui a été joué.
        seeds = last_unique(q.head().iter().map(|item| item.track.key()), MAX_SEEDS);
    }
    let queue_keys = q.items.iter().map(|item| item.track.key());
    let exclude = last_unique(state.offered.iter().map(String::as_str).chain(queue_keys), MAX_EXCLUDE);
    let playlist_id = q
        .context_id
        .as_deref()
        .and_then(|context| context.strip_prefix("playlist:"))
        .map(str::to_owned);
    SuggestionsRequest {
        seeds,
        exclude,
        count: SUGGESTION_BATCH,
        playlist_id,
    }
}

/// La file avec ces titres SUGGÉRÉS au bout (dans la suite du contexte), sans doublon de la file ; `None` :
/// rien de neuf, ou plus de file. PUR.
pub fn continue_with(q: &QueueState, tracks: &[TrackRef], uids: &mut QueueUids) -> Option<QueueState> {
    if q.cursor < 0 {
        return None;
    }
    let mut known: HashSet<&str> = q.items.iter().map(|item| item.track.key()).collect();
    let fresh: Vec<TrackRef> = tracks
        .iter()
        .filter(|track| !track.key().is_empty() && known.insert(track.key()))
        .cloned()
        .collect();
    if fresh.is_empty() {
        return None;
    }
    let mut added = wrap_tracks(&fresh, uids);
    for item in &mut added {
        item.suggested = true;
    }
    let mut next = q.clone();
    next.original.extend(added.iter().map(|item| item.uid.clone()));
    next.items.extend(added);
    Some(next)
}

#[cfg(test)]
mod host_tests;
#[cfg(test)]
mod page_host_tests;
#[cfg(test)]
mod page_tests;
#[cfg(test)]
mod tail_tests;
#[cfg(test)]
mod tests;

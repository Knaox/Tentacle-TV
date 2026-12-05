//! La rubrique « Suggestions pour la suite » de la PAGE d'une playlist (S1205) — PURE.
//!
//! Sous le dernier titre d'une playlist, cinq titres suggérés, à part : ceux que la lecture jouera après elle.
//! - Les conditions sont celles de la lecture continue : réglage allumé, capacité `music.suggestions`, en ligne,
//!   répétition coupée. Sinon, pas de rubrique.
//! - UNE SEULE VÉRITÉ : si la file vient de cette playlist et porte des suggestions, la page montre le LOT de la
//!   file (`tail::shown_lot`). Sinon elle montre le sien — demandé UNE fois, quand le bas de la page va être vu,
//!   gardé pour la séance — et la file lancée depuis cette playlist l'ADOPTE (`adoption`) : ce sont eux qui jouent.
//! - Toucher un titre de la rubrique le joue, la suite continue (`tap`).

use std::collections::HashSet;

use super::tail::{is_continued, playlist_of, shown_lot};
use super::{
    Conditions, ContinuationState, MAX_EXCLUDE, MAX_SEEDS, SUGGESTION_BATCH, SuggestionsRequest, continue_with,
    last_unique,
};
use crate::octave::playability::PlayabilityBook;
use crate::octave::queue::{
    CreateQueueOptions, QueueItem, QueueState, QueueUids, RepeatMode, carry_user_queue, create_queue,
};
use crate::octave::track::TrackRef;

/// Après une demande qui n'a rien rendu, la page ne redemande pas avant ce délai (pas de boucle de réessais).
pub const PAGE_RETRY_MS: f64 = 60_000.0;

/// Le lot de la page d'une playlist, pour la séance.
#[derive(Clone, Debug, Default)]
pub struct PageLot {
    /// Les titres montrés, dans l'ordre où ils se liront.
    pub tracks: Vec<TrackRef>,
    /// Sa demande est partie : une seule à la fois.
    pub in_flight: bool,
    /// Quand une demande n'a rien rendu.
    pub dry_at_ms: Option<f64>,
}

/// Ce que la page d'une playlist montre sous son dernier titre.
#[derive(Debug, PartialEq)]
pub enum PageView<'a> {
    /// Pas de rubrique (une condition manque).
    Hidden,
    /// Le lot de la file en cours, qui vient de cette playlist.
    FromQueue(Vec<&'a QueueItem>),
    /// Le lot que la page a demandé (ou le dernier que la file a montré).
    FromPage(&'a [TrackRef]),
    /// Rien encore : à demander quand le bas de la page va être vu.
    Missing,
}

fn allowed(q: &QueueState, when: Conditions) -> bool {
    when.enabled && when.capability && when.online && q.repeat == RepeatMode::Off
}

/// La rubrique de la page de la playlist `playlist_id`. PUR.
pub fn page_view<'a>(
    q: &'a QueueState,
    state: &'a ContinuationState,
    when: Conditions,
    playlist_id: &str,
) -> PageView<'a> {
    if !allowed(q, when) {
        return PageView::Hidden;
    }
    if playlist_of(q) == Some(playlist_id) {
        let lot = shown_lot(q, &state.lots);
        if !lot.is_empty() {
            return PageView::FromQueue(lot);
        }
    }
    match state.pages.get(playlist_id) {
        Some(page) if !page.tracks.is_empty() => PageView::FromPage(&page.tracks),
        _ => PageView::Missing,
    }
}

/// Le bas de la page va être vu : faut-il demander son lot, et quoi ? `keys` : les titres de la playlist, dans
/// l'ordre affiché. `None` : rien à demander (rubrique déjà là, cachée, demande en vol, réponse vide récente). PUR.
pub fn page_due(
    q: &QueueState,
    state: &ContinuationState,
    when: Conditions,
    playlist_id: &str,
    keys: &[String],
    now_ms: f64,
) -> Option<SuggestionsRequest> {
    if keys.is_empty() || page_view(q, state, when, playlist_id) != PageView::Missing {
        return None;
    }
    let from_here = playlist_of(q) == Some(playlist_id);
    // La file de cette playlist a déjà sa demande en vol : sa réponse fera la rubrique.
    if from_here && state.in_flight {
        return None;
    }
    if let Some(page) = state.pages.get(playlist_id) {
        let dry = page.dry_at_ms.is_some_and(|at| now_ms - at < PAGE_RETRY_MS);
        if page.in_flight || dry {
            return None;
        }
    }
    let own = keys.iter().map(String::as_str);
    let queue_keys = q.items.iter().filter(|_| from_here).map(|item| item.track.key());
    let exclude = last_unique(
        state
            .offered
            .iter()
            .map(String::as_str)
            .chain(queue_keys)
            .chain(own.clone()),
        MAX_EXCLUDE,
    );
    Some(SuggestionsRequest {
        seeds: last_unique(own, MAX_SEEDS),
        exclude,
        count: SUGGESTION_BATCH,
        playlist_id: Some(playlist_id.to_owned()),
    })
}

/// La file vient d'une playlist dont la page a son lot, et n'a encore AUCUNE suggestion de la lecture continue :
/// ce lot est le sien (il s'enfile sans rien demander au serveur). PUR.
pub fn adoption<'a>(q: &QueueState, state: &'a ContinuationState, when: Conditions) -> Option<&'a [TrackRef]> {
    if !allowed(q, when) || state.in_flight || q.items.iter().any(is_continued) {
        return None;
    }
    let page = state.pages.get(playlist_of(q)?)?;
    (!page.tracks.is_empty()).then_some(&page.tracks[..])
}

/// Ce que la file en cours a montré en dernier sur la page de SA playlist : ce lot devient celui de la page
/// (la file quittée, la page montre encore ces titres-là, et les rend à la file relancée). `None` : rien à noter.
pub fn shown_by_queue(q: &QueueState, state: &ContinuationState) -> Option<(String, Vec<TrackRef>)> {
    let id = playlist_of(q)?;
    let lot = shown_lot(q, &state.lots);
    if lot.is_empty() {
        return None;
    }
    let known = state.pages.get(id).map(|page| page.tracks.as_slice()).unwrap_or(&[]);
    let same = known.len() == lot.len() && known.iter().zip(&lot).all(|(a, b)| a.key() == b.track.key());
    (!same).then(|| (id.to_owned(), super::tail::tracks_of(&lot)))
}

/// Ce que fait un titre TOUCHÉ dans la rubrique.
#[derive(Debug, PartialEq)]
pub enum Tap {
    /// Il est dans la file de cette playlist : on y saute.
    Jump(String),
    /// La file n'est pas celle de cette playlist : elle le devient — la playlist (passée), puis le lot, la
    /// lecture sur ce titre. Les `uid` du lot, pour les arrivées de la séance.
    Launch(QueueState, Vec<String>),
}

/// Toucher le titre `key` de la rubrique de `playlist_id` ; `tracks` : la playlist dans l'ordre affiché.
/// `None` : ce titre n'est ni dans la file ni dans le lot de la page. PUR.
pub fn tap(
    q: &QueueState,
    state: &ContinuationState,
    playlist_id: &str,
    key: &str,
    tracks: &[TrackRef],
    uids: &mut QueueUids,
    book: &PlayabilityBook,
) -> Option<Tap> {
    if playlist_of(q) == Some(playlist_id) {
        let found = q
            .items
            .iter()
            .find(|item| is_continued(item) && item.track.key() == key);
        if let Some(item) = found {
            return Some(Tap::Jump(item.uid.clone()));
        }
    }
    let lot = &state.pages.get(playlist_id)?.tracks;
    if !lot.iter().any(|track| track.key() == key) {
        return None;
    }
    // La playlist entière est « passée » : rien à battre, l'aléatoire de la file reste ce qu'il est.
    let options = CreateQueueOptions {
        shuffle: Some(false),
        repeat: Some(q.repeat),
        context_id: Some(format!("playlist:{playlist_id}")),
    };
    let base = create_queue(tracks, 0, &options, &mut || 0.0, uids, book);
    let own: HashSet<&str> = base.items.iter().map(|item| item.uid.as_str()).collect();
    let mut next = continue_with(&base, lot, uids)?;
    let at = next
        .items
        .iter()
        .position(|item| is_continued(item) && item.track.key() == key)?;
    next.cursor = at as i64;
    next.shuffle = q.shuffle;
    let lot_uids = next
        .items
        .iter()
        .filter(|item| !own.contains(item.uid.as_str()))
        .map(|item| item.uid.clone())
        .collect();
    Some(Tap::Launch(carry_user_queue(q, next), lot_uids))
}

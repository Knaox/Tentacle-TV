//! LES LISTES OUVERTES, telles que le moteur les tient : de quoi composer leur page sans rien redemander.
//!
//! - UN GESTE pose son image (`hold`, `show`, `release`) avant que le serveur ait répondu ; rien ne se relit par-dessus elle
//!   avant sa fin, et une réponse partie avant lui ne sert pas : elle dirait l'état d'avant.
//! - UNE NOUVELLE ne périme que la source dont elle parle : un tri changé ailleurs ne redemande pas mille titres. Ce que le
//!   moteur annonce de lui-même (une suite de likés, une attente reconnue) ne périme rien.

use std::collections::{HashSet, VecDeque};

use super::compose::{Facts, playlist_of};
use crate::context::CoreContext;
use crate::door::Event;
use crate::freshness::{FreshnessEvent, Subject, stale};
use crate::octave::OctaveEvent;
use crate::octave::lists::list_order::MusicListPrefs;

/// Les listes tenues : celle qu'on regarde et ses voisines.
const KEPT: usize = 4;

/// De quoi une page se compose, chacun à sa fraîcheur.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Titles,
    Prefs,
    Pending,
    Enrich,
}

const SOURCES: usize = 4;
/// Ce que vaut chaque source sans nouvelle d'elle, en ms (les durées des lectures d'avant).
const FRESH_MS: [i64; SOURCES] = [30_000, 30_000, 60_000, 60_000];

pub(super) struct Held {
    key: String,
    pub(super) facts: Facts,
    /// Quand chaque source a été lue ; `None` : jamais, ou périmée depuis.
    read_at: [Option<i64>; SOURCES],
    /// Une nouvelle est arrivée pendant sa lecture : la réponse est déjà d'hier.
    missed: [bool; SOURCES],
    /// L'extension et « Enrichir » sont en route.
    pub(super) side: bool,
    /// Le tour de lecture des likés : une page d'un tour passé ne s'y ajoute pas.
    pub(super) turn: u64,
    /// Des gestes en cours : ce qui est montré est leur image.
    busy: usize,
    /// Change à chaque geste : une réponse partie avant lui est trop vieille.
    epoch: u64,
}

#[derive(Default)]
struct Book {
    held: VecDeque<Held>,
    watching: bool,
    /// Le moteur annonce sa propre page : rien n'est périmé.
    telling: bool,
    turn: u64,
    /// Les listes que le serveur a refusées pour de bon : leur page gardée ne se montre plus.
    refused: HashSet<String>,
}

pub(super) fn with_held<T>(context: &CoreContext, key: &str, work: impl FnOnce(&mut Held) -> T) -> Option<T> {
    context.with_state(|book: &mut Book| book.held.iter_mut().find(|held| held.key == key).map(work))
}

/// Ce qui est tenu de cette liste.
pub fn held(context: &CoreContext, key: &str) -> Option<Facts> {
    with_held(context, key, |held| held.facts.clone()).filter(|facts| facts.source.is_object())
}

/// Un geste commence : son image se posera sur la liste ouverte, et rien ne la relira avant sa fin. Rend l'image d'avant ;
/// `None` : cette liste n'est pas ouverte.
pub fn hold(context: &CoreContext, key: &str) -> Option<Facts> {
    let before = held(context, key)?;
    with_held(context, key, |held| {
        held.busy += 1;
        held.epoch += 1;
    });
    Some(before)
}

/// L'image d'un geste : la liste se recompose à l'écran, sans réseau.
pub fn show(context: &CoreContext, key: &str, work: impl FnOnce(&mut Facts)) {
    if with_held(context, key, |held| (held.busy > 0).then(|| work(&mut held.facts)))
        .flatten()
        .is_some()
    {
        announce(context, key);
    }
}

/// Le geste est fini. `revert` : il est refusé, l'image d'avant revient. Dans les deux cas, le serveur dira la suite.
pub fn release(context: &CoreContext, key: &str, revert: Option<Facts>) {
    let back = with_held(context, key, |held| {
        if held.busy == 0 {
            return false;
        }
        held.busy -= 1;
        held.epoch += 1;
        held.read_at[Source::Titles as usize] = None;
        held.read_at[Source::Pending as usize] = None;
        let Some(before) = revert else { return false };
        held.facts = before;
        true
    });
    if back == Some(true) {
        announce(context, key);
    }
}

/// Cette playlist n'est plus.
pub fn drop_list(context: &CoreContext, key: &str) {
    context.with_state(|book: &mut Book| book.held.retain(|held| held.key != key));
}

/// Une autre séance : ses listes ne sont pas celles d'avant.
pub(crate) fn forget(context: &CoreContext) {
    context.with_state(|book: &mut Book| {
        book.held.clear();
        book.refused.clear();
    });
}

/// Le serveur a refusé cette liste, ou l'a rendue de nouveau.
pub(super) fn refuse(context: &CoreContext, key: &str, refused: bool) {
    context.with_state(|book: &mut Book| {
        if refused {
            book.held.retain(|held| held.key != key);
            book.refused.insert(key.to_owned());
        } else {
            book.refused.remove(key);
        }
    });
}

pub(super) fn is_refused(context: &CoreContext, key: &str) -> bool {
    context.read_state(|book: &Book| book.refused.contains(key))
}

/// Une lecture part : l'image qu'elle trouvera en revenant doit être la même.
pub(super) fn asking(context: &CoreContext, key: &str, source: Source) -> u64 {
    with_held(context, key, |held| {
        held.missed[source as usize] = false;
        held.epoch
    })
    .unwrap_or_default()
}

/// Range ce qui vient d'être lu ; `asked` : ce qu'a rendu `asking`. Un geste depuis : la réponse dirait l'état d'avant.
pub(super) fn put(context: &CoreContext, key: &str, source: Source, asked: u64, work: impl FnOnce(&mut Held)) {
    let now = context.now_ms();
    with_held(context, key, |held| {
        if held.epoch == asked {
            held.read_at[source as usize] = (!held.missed[source as usize]).then_some(now);
            work(held);
        }
    });
}

pub(super) fn due(context: &CoreContext, key: &str, source: Source) -> bool {
    let now = context.now_ms();
    with_held(context, key, |held| {
        let old = |at: i64| !(0..FRESH_MS[source as usize]).contains(&(now - at));
        held.busy == 0 && held.read_at[source as usize].is_none_or(old)
    })
    .unwrap_or(false)
}

/// La liste a une place, la plus récente devant.
pub(super) fn open(context: &CoreContext, key: &str) {
    context.with_state(|book: &mut Book| {
        let known = book.held.iter().position(|held| held.key == key);
        let held = known.and_then(|at| book.held.remove(at)).unwrap_or_else(|| Held {
            key: key.to_owned(),
            facts: Facts::default(),
            read_at: [None; SOURCES],
            missed: [false; SOURCES],
            side: false,
            turn: 0,
            busy: 0,
            epoch: 0,
        });
        book.held.push_front(held);
        book.held.truncate(KEPT);
    });
}

pub(super) fn next_turn(context: &CoreContext) -> u64 {
    context.with_state(|book: &mut Book| {
        book.turn += 1;
        book.turn
    })
}

/// La vue de cette liste est à relire, et rien n'est à redemander au réseau.
pub(super) fn announce(context: &CoreContext, key: &str) {
    let (subject, name) = match playlist_of(key) {
        Some(id) => (Subject::MusicPlaylists, id),
        None => (Subject::MusicLikes, key),
    };
    context.with_state(|book: &mut Book| book.telling = true);
    stale::announce_named(context, vec![subject], Some(vec![name.to_owned()]));
    context.with_state(|book: &mut Book| book.telling = false);
}

/// Un ordre choisi ici : à l'image tout de suite.
pub(super) fn order(context: &CoreContext, key: &str, prefs: MusicListPrefs) {
    let now = context.now_ms();
    with_held(context, key, |held| {
        held.epoch += 1;
        held.read_at[Source::Prefs as usize] = Some(now);
        held.facts.prefs = Some(prefs);
    });
}

/// Ce que cette nouvelle périme de cette liste.
fn perished(key: &str, about: &[Subject], names: Option<&[String]>) -> Vec<Source> {
    let named = |name: &str| names.is_none_or(|names| names.iter().any(|one| one == name));
    let playlist = playlist_of(key);
    about
        .iter()
        .flat_map(|subject| -> &[Source] {
            match (subject, playlist) {
                (Subject::MusicPlaylists, Some(id)) if named(id) => &[Source::Titles],
                (Subject::MusicLikes, None) if named(key) => &[Source::Titles],
                (Subject::MusicLibrary, _) => &[Source::Titles, Source::Pending],
                (Subject::MusicOrders, _) if named(key) => &[Source::Prefs],
                (Subject::MusicPending, _) => &[Source::Pending],
                (Subject::MusicEnrich, Some(id)) if named(id) => &[Source::Enrich],
                (Subject::Extensions | Subject::Server | Subject::Rights, _) => {
                    &[Source::Titles, Source::Prefs, Source::Pending, Source::Enrich]
                }
                _ => &[],
            }
        })
        .copied()
        .collect()
}

fn on_event(context: &CoreContext, event: &Event) {
    match event {
        Event::Freshness(FreshnessEvent::Stale { about, names, .. }) => context.with_state(|book: &mut Book| {
            if book.telling {
                return;
            }
            for held in &mut book.held {
                for source in perished(&held.key, about, names.as_deref()) {
                    held.read_at[source as usize] = None;
                    held.missed[source as usize] = true;
                }
            }
        }),
        Event::Freshness(FreshnessEvent::Rights | FreshnessEvent::Everything { .. }) => {
            context.with_state(|book: &mut Book| {
                for held in &mut book.held {
                    held.read_at = [None; SOURCES];
                    held.missed = [true; SOURCES];
                }
            });
        }
        Event::Octave(OctaveEvent::FavoritesChanged { changes }) => context.with_state(|book: &mut Book| {
            for held in &mut book.held {
                for change in changes {
                    held.facts.heart(&format!("jf:{}", change.jellyfin_id), change.favorite);
                }
            }
        }),
        Event::Octave(OctaveEvent::HeartChanged { key, on }) => context.with_state(|book: &mut Book| {
            for held in &mut book.held {
                held.facts.heart(key, *on);
            }
        }),
        _ => {}
    }
}

/// Suit les nouvelles, dès la première liste ouverte.
pub(super) fn watch(context: &CoreContext) {
    if context.with_state(|book: &mut Book| std::mem::replace(&mut book.watching, true)) {
        return;
    }
    let listener = context.clone();
    context.events.watch(move |event| on_event(&listener, event));
}

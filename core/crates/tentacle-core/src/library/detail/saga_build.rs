//! L'ORDRE de la saga — `buildSagaView` (`sagaModel.ts`), volets ABSENTS compris : les films de la
//! bibliothèque à leur rang TMDB, puis ceux que les extensions savent donner (sans les jumeaux de la
//! bibliothèque, ni deux fois le même), le tout trié par rang, année, titre ; le prochain à voir se
//! cherche sur la saga ENTIÈRE (un volet manquant peut être « À suivre »).
use std::collections::HashSet;

use super::{Response, SagaAbsentEntry, SagaCue, SagaEntry, SagaView, sorted_parts};
use crate::extensions::search_read::{ExternalSearchItem, LibraryTwin, without_library_twins};
use crate::jellyfin::models::MediaItem;

/// Un volet, de la bibliothèque ou absent, le temps du tri (la fiche Jellyfin, lourde, en boîte).
enum Slot {
    Library(Box<SagaEntry>),
    Absent(Box<SagaAbsentEntry>),
}

impl Slot {
    fn position(&self) -> Option<u32> {
        match self {
            Self::Library(entry) => entry.position,
            Self::Absent(entry) => entry.position,
        }
    }

    fn year(&self) -> Option<i64> {
        match self {
            Self::Library(entry) => year_of(&entry.item),
            Self::Absent(entry) => entry.item.year.map(|year| year as i64),
        }
    }

    fn title(&self) -> &str {
        match self {
            Self::Library(entry) => &entry.item.name,
            Self::Absent(entry) => &entry.item.title,
        }
    }

    fn library(&self) -> Option<&MediaItem> {
        match self {
            Self::Library(entry) => Some(&entry.item),
            Self::Absent(_) => None,
        }
    }
}

fn year_of(item: &MediaItem) -> Option<i64> {
    item.production_year.map(i64::from).or_else(|| {
        let date = item.premiere_date.as_deref()?;
        date.get(..4)?.parse().ok()
    })
}

fn played_at(item: &MediaItem) -> i64 {
    let date = item
        .user_data
        .as_ref()
        .and_then(|data| data.last_played_date.as_deref());
    date.and_then(crate::library::detail::iso_date::parse_iso_ms)
        .unwrap_or(0)
}

pub(super) fn played(item: &MediaItem) -> bool {
    item.user_data.as_ref().is_some_and(|data| data.played == Some(true))
}

fn position_ticks(item: &MediaItem) -> i64 {
    item.user_data
        .as_ref()
        .and_then(|data| data.playback_position_ticks)
        .unwrap_or(0)
}

/// `nextKey` : un film ENTAMÉ se reprend ; sinon le successeur du dernier VU (par date, à défaut par
/// l'ordre) ; rien de vu : le premier. Le dernier vu clôt la saga.
fn next_index(slots: &[Slot]) -> Option<(usize, SagaCue)> {
    let library = |index: usize| slots[index].library();
    let most_recent = |indices: &[usize]| {
        indices.iter().copied().reduce(|best, index| {
            let at = |index: usize| library(index).map_or(0, played_at);
            if at(index) >= at(best) { index } else { best }
        })
    };
    let started: Vec<usize> = (0..slots.len())
        .filter(|&index| library(index).is_some_and(|item| !played(item) && position_ticks(item) > 0))
        .collect();
    if let Some(index) = most_recent(&started) {
        return Some((index, SagaCue::Resume));
    }
    let finished: Vec<usize> = (0..slots.len())
        .filter(|&index| library(index).is_some_and(played))
        .collect();
    let Some(&last) = finished.last() else {
        return (!slots.is_empty()).then_some((0, SagaCue::UpNext));
    };
    let anchor = if finished
        .iter()
        .any(|&index| library(index).is_some_and(|item| played_at(item) > 0))
    {
        most_recent(&finished)?
    } else {
        last
    };
    (anchor + 1 < slots.len()).then_some((anchor + 1, SagaCue::UpNext))
}

/// Le TMDB d'un film de la bibliothèque : celui que le serveur a noté, sinon `ProviderIds.Tmdb`.
fn tmdb_of(response: &Response, item: &MediaItem) -> Option<i64> {
    let member = response
        .members
        .iter()
        .find(|(id, _)| *id == item.id)
        .and_then(|(_, tmdb)| *tmdb);
    member.or_else(|| {
        let ids = item.provider_ids.as_ref()?;
        ids.iter().find_map(|(name, value)| {
            let id: i64 = value.parse().ok()?;
            (name.eq_ignore_ascii_case("Tmdb") && id > 0).then_some(id)
        })
    })
}

/// `buildSagaView` : `external` = les volets absents tels que chaque extension les rend (son
/// identifiant, ses titres) ; `None` sous deux volets.
pub(super) fn build_view(
    response: &Response,
    items: Vec<MediaItem>,
    external: &[(String, Vec<ExternalSearchItem>)],
    current_id: &str,
) -> Option<SagaView> {
    let parts = response.parts.as_ref().map(|parts| sorted_parts(parts.clone()));
    let rank_of = |tmdb: i64| {
        parts
            .as_ref()?
            .iter()
            .position(|part| part.tmdb_id == tmdb)
            .map(|index| index as u32 + 1)
    };
    let twins: Vec<LibraryTwin> = items
        .iter()
        .map(|item| LibraryTwin {
            name: item.name.clone(),
            year: item.production_year.map(f64::from),
        })
        .collect();
    let (mut seen, mut owned) = (HashSet::new(), HashSet::new());
    let mut slots: Vec<Slot> = Vec::new();
    for item in items {
        if !seen.insert(item.id.clone()) {
            continue;
        }
        let tmdb = tmdb_of(response, &item);
        owned.extend(tmdb);
        let position = tmdb.and_then(rank_of);
        slots.push(Slot::Library(Box::new(SagaEntry {
            item,
            position,
            cue: None,
        })));
    }
    for (plugin_id, items) in external {
        for item in without_library_twins(items, &twins) {
            let key = match item.tmdb_id {
                Some(tmdb) => format!("tmdb:{tmdb}"),
                None => format!("{plugin_id}:{}", item.id),
            };
            if item.tmdb_id.is_some_and(|tmdb| owned.contains(&tmdb)) || !seen.insert(key.clone()) {
                continue;
            }
            owned.extend(item.tmdb_id);
            let position = item.tmdb_id.and_then(rank_of);
            slots.push(Slot::Absent(Box::new(SagaAbsentEntry {
                key,
                plugin_id: plugin_id.clone(),
                item,
                position,
                cue: None,
                at: 0,
            })));
        }
    }
    if slots.len() < 2 {
        return None;
    }
    slots.sort_by(|a, b| {
        let rank = |slot: &Slot| slot.position().map_or(i64::MAX, i64::from);
        let year = |slot: &Slot| slot.year().unwrap_or(i64::MAX);
        rank(a)
            .cmp(&rank(b))
            .then(year(a).cmp(&year(b)))
            .then_with(|| a.title().cmp(b.title()))
    });
    let next = next_index(&slots);
    let unranked = slots.iter().filter(|slot| slot.position().is_none()).count() as u32;
    let (mut entries, mut absent) = (Vec::new(), Vec::new());
    for (index, slot) in slots.into_iter().enumerate() {
        let next_cue = next.filter(|(next_index, _)| *next_index == index).map(|(_, cue)| cue);
        match slot {
            Slot::Library(mut entry) => {
                entry.cue = if entry.item.id == current_id {
                    Some(SagaCue::Current)
                } else {
                    next_cue
                };
                entries.push(*entry);
            }
            // Un volet manquant n'est jamais repris : seulement « À suivre ».
            Slot::Absent(mut entry) => {
                entry.cue = next_cue.map(|_| SagaCue::UpNext);
                entry.at = index as u32;
                absent.push(*entry);
            }
        }
    }
    Some(SagaView {
        name: response.name.clone(),
        part_count: parts.as_ref().map(|parts| parts.len() as u32 + unranked),
        in_library: entries.len() as u32,
        watched: entries.iter().filter(|entry| played(&entry.item)).count() as u32,
        entries,
        absent,
        parts: Vec::new(),
        count: Vec::new(),
    })
}

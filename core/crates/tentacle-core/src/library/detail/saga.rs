//! LA SAGA d'un film — `useSaga` (api-client), `sagaModel.ts` (shared) : le nom TMDB de la saga, ses volets
//! DE LA BIBLIOTHÈQUE dans l'ordre (rang, année, titre), « Cette fiche », « Reprendre » ou « À suivre », et le
//! résumé (« 8 films · 6 dans la bibliothèque · 2 vus »). `GET /api/sagas/:id` (serveur), puis les films relus
//! chez Jellyfin avec l'état « vu » du compte. Aucune rangée sous deux volets. Les volets ABSENTS ne viennent que
//! des extensions (contrat `titles`, D-45) : non portés.
#[cfg(test)]
#[path = "saga_tests.rs"]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::remote::fetch::Remote;

/// Ce que la fiche demande des films de la saga (`ITEM_FIELDS`).
const ITEM_FIELDS: &str = "Overview,PrimaryImageAspectRatio,ProviderIds,ParentId,MediaSources";

/// Ce que la petite ligne d'une carte dit de plus que l'année.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaCue")]
pub enum SagaCue {
    Current,
    Resume,
    UpNext,
}

/// Un volet de la bibliothèque, à son rang.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaEntryView")]
pub struct SagaEntry {
    pub item: MediaItem,
    /// Rang dans la saga (1 = le premier sorti) ; `null` sans TMDB.
    pub position: Option<u32>,
    pub cue: Option<SagaCue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaViewModel")]
pub struct SagaView {
    /// Nom TMDB localisé ; `null` : le titre générique (« De la même saga »).
    pub name: Option<String>,
    pub entries: Vec<SagaEntry>,
    /// Volets de la saga, sortis ou annoncés ; `null` sans TMDB.
    pub part_count: Option<u32>,
    pub in_library: u32,
    pub watched: u32,
}

/// Un volet selon TMDB.
struct Part {
    tmdb_id: i64,
    release_date: Option<String>,
}

/// La réponse du serveur, relue champ par champ (`readSagaResponse`).
struct Response {
    name: Option<String>,
    parts: Option<Vec<Part>>,
    members: Vec<(String, Option<i64>)>,
}

fn is_item_id(id: &str) -> bool {
    (32..=36).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn read_response(body: &Value) -> Option<Response> {
    let members = body
        .get("members")?
        .as_array()?
        .iter()
        .filter_map(|member| {
            let id = member.get("itemId")?.as_str().filter(|id| is_item_id(id))?;
            let tmdb = member.get("tmdbId").and_then(Value::as_i64).filter(|id| *id > 0);
            Some((id.to_owned(), tmdb))
        })
        .collect();
    let saga = body
        .get("saga")
        .filter(|saga| saga.get("name").is_some_and(Value::is_string));
    let parts = saga.and_then(|saga| saga.get("parts")?.as_array()).map(|parts| {
        parts
            .iter()
            .filter(|part| part.get("title").is_some_and(Value::is_string))
            .filter_map(|part| {
                Some(Part {
                    tmdb_id: part.get("tmdbId")?.as_i64()?,
                    release_date: part.get("releaseDate").and_then(Value::as_str).map(str::to_owned),
                })
            })
            .collect()
    });
    Some(Response {
        name: saga.and_then(|saga| saga.get("name")?.as_str()).map(str::to_owned),
        parts,
        members,
    })
}

/// `sortSagaParts` : par date de sortie ; un volet sans date passe après, dans l'ordre de TMDB.
fn sorted_parts(mut parts: Vec<Part>) -> Vec<Part> {
    parts.sort_by(|a, b| match (&a.release_date, &b.release_date) {
        (Some(left), Some(right)) => left.cmp(right),
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    });
    parts
}

/// L'identifiant TMDB de la saga d'un FILM (`sagaCollectionIdOf`), clé sans casse, entier positif.
pub fn saga_collection_id(item: &Value) -> Option<i64> {
    if item.get("Type").and_then(Value::as_str) != Some("Movie") {
        return None;
    }
    provider_number(item.get("ProviderIds"), "TmdbCollection")
}

fn provider_number(ids: Option<&Value>, key: &str) -> Option<i64> {
    ids?.as_object()?.iter().find_map(|(name, value)| {
        let id: i64 = value.as_str()?.parse().ok()?;
        (name.eq_ignore_ascii_case(key) && id > 0).then_some(id)
    })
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

fn played(item: &MediaItem) -> bool {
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
fn next_index(entries: &[SagaEntry]) -> Option<(usize, SagaCue)> {
    let most_recent = |indices: &[usize]| {
        indices.iter().copied().reduce(|best, index| {
            if played_at(&entries[index].item) >= played_at(&entries[best].item) {
                index
            } else {
                best
            }
        })
    };
    let started: Vec<usize> = (0..entries.len())
        .filter(|&index| !played(&entries[index].item) && position_ticks(&entries[index].item) > 0)
        .collect();
    if let Some(index) = most_recent(&started) {
        return Some((index, SagaCue::Resume));
    }
    let finished: Vec<usize> = (0..entries.len())
        .filter(|&index| played(&entries[index].item))
        .collect();
    let Some(&last) = finished.last() else {
        return (!entries.is_empty()).then_some((0, SagaCue::UpNext));
    };
    let anchor = if finished.iter().any(|&index| played_at(&entries[index].item) > 0) {
        most_recent(&finished)?
    } else {
        last
    };
    (anchor + 1 < entries.len()).then_some((anchor + 1, SagaCue::UpNext))
}

/// `buildSagaView` (sans les volets absents) : `None` sous deux volets.
fn build_view(response: &Response, items: Vec<MediaItem>, current_id: &str) -> Option<SagaView> {
    let parts = response.parts.as_ref().map(|parts| {
        sorted_parts(
            parts
                .iter()
                .map(|part| Part {
                    tmdb_id: part.tmdb_id,
                    release_date: part.release_date.clone(),
                })
                .collect(),
        )
    });
    let rank_of = |tmdb: i64| {
        parts
            .as_ref()?
            .iter()
            .position(|part| part.tmdb_id == tmdb)
            .map(|index| index as u32 + 1)
    };
    let mut seen = std::collections::HashSet::new();
    let mut entries: Vec<SagaEntry> = Vec::new();
    for item in items {
        if !seen.insert(item.id.clone()) {
            continue;
        }
        let member = response
            .members
            .iter()
            .find(|(id, _)| *id == item.id)
            .and_then(|(_, tmdb)| *tmdb);
        let tmdb = member.or_else(|| {
            let ids = item.provider_ids.as_ref()?;
            ids.iter().find_map(|(name, value)| {
                let id: i64 = value.parse().ok()?;
                (name.eq_ignore_ascii_case("Tmdb") && id > 0).then_some(id)
            })
        });
        let position = tmdb.and_then(rank_of);
        entries.push(SagaEntry {
            item,
            position,
            cue: None,
        });
    }
    if entries.len() < 2 {
        return None;
    }
    entries.sort_by(|a, b| {
        let rank = |entry: &SagaEntry| entry.position.map_or(i64::MAX, i64::from);
        let year = |entry: &SagaEntry| year_of(&entry.item).unwrap_or(i64::MAX);
        rank(a)
            .cmp(&rank(b))
            .then(year(a).cmp(&year(b)))
            .then_with(|| a.item.name.cmp(&b.item.name))
    });
    let next = next_index(&entries);
    for (index, entry) in entries.iter_mut().enumerate() {
        if entry.item.id == current_id {
            entry.cue = Some(SagaCue::Current);
        } else if let Some((next_index, cue)) = next
            && next_index == index
        {
            entry.cue = Some(cue);
        }
    }
    let unranked = entries.iter().filter(|entry| entry.position.is_none()).count() as u32;
    Some(SagaView {
        name: response.name.clone(),
        part_count: parts.as_ref().map(|parts| parts.len() as u32 + unranked),
        in_library: entries.len() as u32,
        watched: entries.iter().filter(|entry| played(&entry.item)).count() as u32,
        entries,
    })
}

/// La saga d'un film de la fiche ; serveur d'avant, direct, saga illisible ou trop courte : `None`.
pub async fn fiche_saga(
    context: &CoreContext,
    collection_id: i64,
    current_id: &str,
) -> Result<Option<SagaView>, Refusal> {
    // Sans serveur Tentacle (direct), pas de saga.
    let Ok(server) = context.tentacle() else {
        return Ok(None);
    };
    let Ok(body) = server.get::<Value>(&format!("/api/sagas/{collection_id}")).await else {
        return Ok(None);
    };
    let Some(response) = read_response(&body) else {
        return Ok(None);
    };
    if response.members.len() < 2 {
        return Ok(None);
    }
    let remote = Remote::open(context)?;
    let ids: Vec<&str> = response.members.iter().map(|(id, _)| id.as_str()).collect();
    let items = remote
        .items(
            &remote.user_path("Items"),
            &[
                ("Ids", &ids.join(",")),
                ("Fields", ITEM_FIELDS),
                ("EnableUserData", "true"),
            ],
        )
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(build_view(&response, items, current_id))
}

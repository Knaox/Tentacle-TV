//! Ce que JELLYFIN sait des bandes-annonces d'un titre, lu avec le jeton du
//! COMPTE — le titre du catalogue en connexion DIRECTE. Portage de
//! `apps/backend/src/services/trailers/catalog/catalogTitle.ts`, moins ce que
//! seul un serveur lit (identifiant TMDB, dates pour AlloCiné) : un film ou une
//! série vaut lui-même ; une saison ou un épisode valent la saison qu'ils
//! désignent, DANS leur série. On y lit les saisons de la série, les
//! `RemoteTrailers` du film ou de la série (des adresses YouTube que Jellyfin a
//! tirées de TMDB avec SA clé), et les bandes-annonces LOCALES du film, de la
//! série et de chaque saison qui en a. Gardé dix minutes par (compte, titre).

use std::collections::HashMap;

use serde_json::Value;

use super::trailer_catalog::TrailerScope;
use super::trailer_preview::preview_item_id_of;
use crate::context::CoreContext;
use crate::jellyfin::JellyfinError;
use crate::library::remote::fetch::Remote;

const FIELDS: &str = "RemoteTrailers,LocalTrailerCount,OriginalTitle";
/// `LOOKUP_TTL_MS` : le survol d'un aperçu relit le titre à chaque fois.
const LOOKUP_TTL_MS: i64 = 600_000;
/// Au-delà, les lectures les plus anciennes partent.
const MEMORY_LIMIT: usize = 400;

/// Une bande-annonce locale : un fichier que l'administrateur a posé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalTrailer {
    pub scope: TrailerScope,
    pub item_id: String,
    pub name: String,
}

/// Une adresse de `RemoteTrailers` (sans type ni langue).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteTrailer {
    pub url: String,
    pub name: Option<String>,
}

/// Le titre d'un catalogue, tel que le compte le voit chez Jellyfin.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryTitle {
    /// Le film ou la série.
    pub owner_id: String,
    pub movie: bool,
    /// La saison visée (une saison, ou celle d'un épisode).
    pub season: Option<f64>,
    pub seasons: Vec<f64>,
    pub remote: Vec<RemoteTrailer>,
    pub local: Vec<LocalTrailer>,
    /// Les noms du titre selon Jellyfin (un libellé de vidéo n'en est pas un bonus).
    pub names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TitleLookup {
    Title(Box<LibraryTitle>),
    /// Absent, invisible pour ce compte, ou sans bande-annonce possible (ni film ni série).
    None,
    /// Jellyfin n'a pas répondu : à redemander.
    Error,
}

/// Les lectures gardées, par (compte, titre).
#[derive(Default)]
pub struct TitleMemory {
    kept: HashMap<(String, String), (i64, TitleLookup)>,
}

enum Read {
    Found(Value),
    Missing,
    Error,
}

async fn read(remote: &Remote, path: &str, query: &[(&str, &str)]) -> Read {
    match remote.get::<Value>(path, query).await {
        Ok(value) => Read::Found(value),
        Err(JellyfinError::NotFound | JellyfinError::Status(400)) => Read::Missing,
        Err(_) => Read::Error,
    }
}

async fn read_item(remote: &Remote, item_id: &str) -> Read {
    read(
        remote,
        &remote.user_path(&format!("Items/{item_id}")),
        &[("Fields", FIELDS)],
    )
    .await
}

fn text<'a>(item: &'a Value, field: &str) -> Option<&'a str> {
    item.get(field).and_then(Value::as_str)
}

fn count(item: &Value, field: &str) -> f64 {
    item.get(field).and_then(Value::as_f64).unwrap_or(0.0)
}

/// `Number.isInteger(item[field])`.
fn integer(item: &Value, field: &str) -> Option<f64> {
    item.get(field)
        .and_then(Value::as_f64)
        .filter(|value| value.fract() == 0.0)
}

async fn local_trailers(remote: &Remote, item_id: &str, scope: TrailerScope) -> Vec<LocalTrailer> {
    let path = remote.user_path(&format!("Items/{item_id}/LocalTrailers"));
    let Ok(list) = remote.get::<Vec<Value>>(&path, &[]).await else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|trailer| {
            Some(LocalTrailer {
                scope: scope.clone(),
                item_id: text(trailer, "Id").and_then(preview_item_id_of)?,
                name: text(trailer, "Name").unwrap_or("").to_owned(),
            })
        })
        .collect()
}

fn remote_trailers(owner: &Value) -> Vec<RemoteTrailer> {
    let list = owner.get("RemoteTrailers").and_then(Value::as_array);
    list.into_iter()
        .flatten()
        .filter_map(|trailer| {
            let url = text(trailer, "Url").filter(|url| !url.is_empty())?;
            Some(RemoteTrailer {
                url: url.to_owned(),
                name: text(trailer, "Name").map(str::to_owned),
            })
        })
        .collect()
}

/// `[...new Set([Name, OriginalTitle])]`, sans les noms vides.
fn names_of(owner: &Value) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in ["Name", "OriginalTitle"].iter().filter_map(|field| text(owner, field)) {
        if !name.trim().is_empty() && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    names
}

async fn lookup(remote: &Remote, item_id: &str) -> TitleLookup {
    let item = match read_item(remote, item_id).await {
        Read::Found(item) => item,
        Read::Missing => return TitleLookup::None,
        Read::Error => return TitleLookup::Error,
    };
    let kind = text(&item, "Type").unwrap_or("");
    let part = matches!(kind, "Episode" | "Season");
    if !part && !matches!(kind, "Movie" | "Series") {
        return TitleLookup::None;
    }
    let owner = if part {
        let Some(series) = text(&item, "SeriesId").and_then(preview_item_id_of) else {
            return TitleLookup::None;
        };
        match read_item(remote, &series).await {
            Read::Found(owner) => owner,
            Read::Missing => return TitleLookup::None,
            Read::Error => return TitleLookup::Error,
        }
    } else {
        item.clone()
    };
    let Some(owner_id) = text(&owner, "Id").and_then(preview_item_id_of) else {
        return TitleLookup::None;
    };
    let movie = text(&owner, "Type") == Some("Movie");
    let season_items: Vec<Value> = if movie {
        Vec::new()
    } else {
        let path = format!("/Shows/{owner_id}/Seasons");
        let query = [("userId", remote.user_id.as_str()), ("Fields", "LocalTrailerCount")];
        match read(remote, &path, &query).await {
            Read::Found(body) => body.get("Items").and_then(Value::as_array).cloned().unwrap_or_default(),
            Read::Missing => Vec::new(),
            Read::Error => return TitleLookup::Error,
        }
    };
    // Les locales : celles du film ou de la série, et celles des saisons qui en ont.
    let owner_scope = if movie {
        TrailerScope::Movie
    } else {
        TrailerScope::Series
    };
    let mut local = Vec::new();
    if count(&owner, "LocalTrailerCount") > 0.0 {
        local.extend(local_trailers(remote, &owner_id, owner_scope).await);
    }
    for season in &season_items {
        let number = integer(season, "IndexNumber").filter(|n| (1.0..=999.0).contains(n));
        let id = text(season, "Id").and_then(preview_item_id_of);
        if let (Some(number), Some(id), true) = (number, id, count(season, "LocalTrailerCount") > 0.0) {
            let scope = TrailerScope::Season { season: number as u32 };
            local.extend(local_trailers(remote, &id, scope).await);
        }
    }
    let season = match kind {
        "Season" => integer(&item, "IndexNumber"),
        "Episode" => integer(&item, "ParentIndexNumber"),
        _ => None,
    };
    TitleLookup::Title(Box::new(LibraryTitle {
        owner_id,
        movie,
        season: season.filter(|_| !movie),
        seasons: season_items
            .iter()
            .filter_map(|season| integer(season, "IndexNumber"))
            .collect(),
        remote: remote_trailers(&owner),
        local,
        names: names_of(&owner),
    }))
}

/// Le titre que `item_id` désigne, vu par le compte de la session. Gardé dix
/// minutes ; une panne de Jellyfin ne se retient pas (la demande suivante relit).
pub async fn library_title(context: &CoreContext, remote: &Remote, item_id: &str) -> TitleLookup {
    let key = (remote.user_id.clone(), item_id.to_owned());
    let now = context.now_ms();
    let known = context.read_state(|memory: &TitleMemory| {
        memory
            .kept
            .get(&key)
            .filter(|(until, _)| *until > now)
            .map(|(_, lookup)| lookup.clone())
    });
    if let Some(known) = known {
        return known;
    }
    let found = lookup(remote, item_id).await;
    if found != TitleLookup::Error {
        let kept = found.clone();
        context.with_state(|memory: &mut TitleMemory| {
            if memory.kept.len() >= MEMORY_LIMIT {
                memory.kept.retain(|_, (until, _)| *until > now);
            }
            if memory.kept.len() >= MEMORY_LIMIT {
                memory.kept.clear();
            }
            memory.kept.insert(key, (now + LOOKUP_TTL_MS, kept));
        });
    }
    found
}

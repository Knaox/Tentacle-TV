//! Les playlists EN DIRECT : celles de Jellyfin, avec le jeton de
//! l'utilisateur — Jellyfin applique ses droits (une playlist d'un autre
//! compte refuse l'écriture).
//!
//! L'ordre se réécrit comme le fait le serveur (`library/playlist_order.rs`,
//! `playlists/playlistService.ts`) : Jellyfin n'ajoute qu'à la FIN, donc on
//! retire à partir du premier rang qui diffère et on remet la fin voulue.
//!
//! Une très grande playlist se lit par PAGES ; au-delà de
//! `FORMAT_ENTRIES_MAX` entrées, ses titres ne portent plus le format de leur
//! fichier (des milliers de fiches de fichier pèseraient des dizaines de
//! mégaoctets) : la source d'un titre le dit au moment de le lire.
//!
//! ⚠️ Pas de verrou par playlist tant que le cœur ne garde pas d'état pour
//! Octave : deux gestes lancés ensemble sur la même playlist ne se suivent
//! pas d'eux-mêmes (le serveur, lui, les met en file).

use serde_json::{Value, json};

use super::MusicCall;
use super::direct::{Direct, IMAGES, INVALID, NOT_FOUND, TRACK_FIELDS, UNSUPPORTED};
use super::direct_entries::{UNAVAILABLE, append, entry_id, entry_pages, entry_refs, refusal, rewrite_to};
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::octave::js;
use crate::octave::library::mapping::row_from_item;
use crate::octave::library::playlist_order::{inserted_order, moved_order, reordered_order};
use crate::octave::library::to_music::{to_playlist, to_track};
use crate::octave::library::{is_jellyfin_id, normalize_id};
use crate::text::js_trim;

/// Au-delà, les titres d'une playlist ne portent plus le format de leur fichier.
const FORMAT_ENTRIES_MAX: u64 = 500;
const PLAYLIST_FIELDS: &str = "ChildCount,CanDelete,CumulativeRunTimeTicks,Overview,Etag";

pub(super) async fn list(direct: &Direct) -> Result<Value, Refusal> {
    let query: Vec<(&str, &str)> = [
        ("IncludeItemTypes", "Playlist"),
        ("Recursive", "true"),
        ("SortBy", "SortName"),
        ("Fields", "ChildCount,CanDelete,CumulativeRunTimeTicks,Etag"),
    ]
    .into_iter()
    .chain(IMAGES)
    .collect();
    let (items, _) = direct.items("/Items", &query).await?;
    // Les playlists AUDIO seulement (une playlist sans type de média en est une).
    let audio = items
        .iter()
        .filter(|item| js::text(item.get("MediaType")).is_none_or(|kind| kind.is_empty() || kind == "Audio"));
    Ok(Value::Array(
        audio.map(|item| to_playlist(item, direct.art())).collect(),
    ))
}

/// La playlist vue PAR ce compte ; introuvable s'il ne la voit pas, ou si ce n'en est pas une.
async fn playlist_item(direct: &Direct, id: &str) -> Result<Value, Refusal> {
    let item = direct.item(id, PLAYLIST_FIELDS).await?;
    (js::text(item.get("Type")) == Some("Playlist"))
        .then_some(item)
        .ok_or(NOT_FOUND)
}

async fn detail(direct: &Direct, id: &str) -> Result<Value, Refusal> {
    let item = playlist_item(direct, id).await?;
    let id = normalize_id(id);
    let small = item.get("ChildCount").and_then(Value::as_u64).unwrap_or(0) <= FORMAT_ENTRIES_MAX;
    let fields = if small { TRACK_FIELDS } else { "ProviderIds" };
    let query: Vec<(&str, &str)> = [("Fields", fields)].into_iter().chain(IMAGES).collect();
    let items = entry_pages(direct, &id, &query).await?;
    let entries: Vec<Value> = items
        .iter()
        .enumerate()
        .filter_map(|(position, entry)| {
            let (entry_id, _) = entry_id(entry)?;
            let row = row_from_item(entry).filter(|row| row.kind == "track")?;
            Some(json!({ "entryId": entry_id, "position": position, "track": to_track(&row, &direct.view()) }))
        })
        .collect();
    let mut playlist = to_playlist(&item, direct.art());
    let description = js::text(item.get("Overview"))
        .map(js_trim)
        .filter(|text| !text.is_empty());
    playlist["description"] = json!(description);
    playlist["entries"] = Value::Array(entries);
    Ok(playlist)
}

async fn create(direct: &Direct, name: &str, item_ids: &[String]) -> Result<Value, Refusal> {
    let name = js_trim(name);
    if name.is_empty() || js::utf16_len(name) > 200 || !item_ids.iter().all(|id| is_jellyfin_id(id)) {
        return Err(INVALID);
    }
    let ids: Vec<String> = item_ids.iter().map(|id| normalize_id(id)).collect();
    let body = json!({ "Name": name, "Ids": ids, "UserId": direct.user_id, "MediaType": "Audio", "IsPublic": false });
    let created: Value = direct.jellyfin.post("/Playlists", &body).await.map_err(refusal)?;
    let id = js::text(created.get("Id"))
        .filter(|id| !id.is_empty())
        .ok_or(UNAVAILABLE)?;
    detail(direct, id).await
}

async fn rename(direct: &Direct, id: &str, name: Option<&str>, description: Option<&str>) -> Result<Value, Refusal> {
    // La description d'une playlist est un champ de l'élément, que Jellyfin ne
    // laisse écrire qu'à un administrateur : hors de portée du jeton d'un compte.
    if description.is_some() {
        return Err(UNSUPPORTED);
    }
    let name = js_trim(name.ok_or(INVALID)?);
    if name.is_empty() || js::utf16_len(name) > 200 {
        return Err(INVALID);
    }
    playlist_item(direct, id).await?;
    let path = format!("/Playlists/{}", normalize_id(id));
    direct
        .jellyfin
        .execute(JellyfinRequest::post(path).json(&json!({ "Name": name })))
        .await
        .map_err(refusal)?;
    detail(direct, id).await
}

pub(super) async fn run(direct: &Direct, call: MusicCall) -> Result<Value, Refusal> {
    match call {
        MusicCall::Playlists => list(direct).await,
        MusicCall::Playlist { id } => detail(direct, &id).await,
        MusicCall::CreatePlaylist { name, item_ids } => create(direct, &name, &item_ids).await,
        MusicCall::UpdatePlaylist { id, name, description } => {
            rename(direct, &id, name.as_deref(), description.as_deref()).await
        }
        MusicCall::DeletePlaylist { id } => {
            playlist_item(direct, &id).await?;
            let path = format!("/Items/{}", normalize_id(&id));
            direct
                .jellyfin
                .execute(JellyfinRequest::delete(path))
                .await
                .map_err(refusal)?;
            Ok(json!({ "ok": true }))
        }
        MusicCall::InsertEntries {
            id, item_ids, position, ..
        } => {
            if !item_ids.iter().all(|item| is_jellyfin_id(item)) {
                return Err(INVALID);
            }
            playlist_item(direct, &id).await?;
            let playlist = normalize_id(&id);
            let ids: Vec<String> = item_ids.iter().map(|item| normalize_id(item)).collect();
            let before = entry_refs(direct, &playlist).await?;
            let desired = inserted_order(&before, &ids, position);
            let fresh: Vec<String> = ids
                .iter()
                .filter(|item| !before.iter().any(|entry| entry.item_id == **item))
                .cloned()
                .collect();
            // Des titres ABSENTS : chaque lot attend d'être vu par Jellyfin avant la relecture qui suit.
            append(direct, &playlist, &fresh, Some(before.len())).await?;
            let after = entry_refs(direct, &playlist).await?;
            rewrite_to(direct, &playlist, &after, &desired).await?;
            detail(direct, &id).await
        }
        MusicCall::MoveEntry { id, entry_id, position } => {
            playlist_item(direct, &id).await?;
            let playlist = normalize_id(&id);
            let current = entry_refs(direct, &playlist).await?;
            let desired = moved_order(&current, &entry_id, position).ok_or(NOT_FOUND)?;
            rewrite_to(direct, &playlist, &current, &desired).await?;
            detail(direct, &id).await
        }
        MusicCall::RemoveEntry { id, entry_id } => {
            playlist_item(direct, &id).await?;
            let playlist = normalize_id(&id);
            let current = entry_refs(direct, &playlist).await?;
            if !current.iter().any(|entry| entry.entry_id == entry_id) {
                return Err(NOT_FOUND);
            }
            let path = format!("/Playlists/{playlist}/Items");
            direct
                .jellyfin
                .execute(JellyfinRequest::delete(path).query("entryIds", entry_id))
                .await
                .map_err(refusal)?;
            detail(direct, &id).await
        }
        MusicCall::ReorderPlaylist { id, entry_ids } => {
            playlist_item(direct, &id).await?;
            let playlist = normalize_id(&id);
            let current = entry_refs(direct, &playlist).await?;
            rewrite_to(direct, &playlist, &current, &reordered_order(&current, &entry_ids)).await?;
            Ok(json!({ "ok": true }))
        }
        _ => Err(UNSUPPORTED),
    }
}

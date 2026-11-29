//! En direct : les artistes, les titres likés, et le favori d'un élément
//! (le cœur d'un titre EST son favori Jellyfin).

use serde_json::{Value, json};

use super::direct::{ALBUM_FIELDS, Direct, INVALID, NOT_FOUND, TRACK_FIELDS, rows, with_common};
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::octave::library::mapping::row_from_item;
use crate::octave::library::paging::{clamp_limit, next_cursor, parse_cursor};
use crate::octave::library::to_music::{to_album, to_artist};
use crate::octave::library::{is_jellyfin_id, normalize_id};

pub(super) async fn artists(direct: &Direct, cursor: Option<&str>, limit: Option<&Value>) -> Result<Value, Refusal> {
    let (offset, limit) = (parse_cursor(cursor), clamp_limit(limit, 50, 200));
    let (start, size) = (offset.to_string(), limit.to_string());
    let query = with_common(&[
        ("SortBy", "SortName"),
        ("SortOrder", "Ascending"),
        ("StartIndex", &start),
        ("Limit", &size),
        ("Fields", "ProviderIds"),
        ("EnableTotalRecordCount", "true"),
    ]);
    let (items, total) = direct.items("/Artists", &query).await?;
    let artists: Vec<Value> = rows(&items, "artist")
        .iter()
        .map(|row| to_artist(row, &direct.view(), true))
        .collect();
    Ok(json!({ "items": artists, "total": total, "cursor": next_cursor(offset, limit, total) }))
}

pub(super) async fn artist(direct: &Direct, id: &str) -> Result<Value, Refusal> {
    let item = direct.item(id, "ProviderIds").await?;
    let row = row_from_item(&item)
        .filter(|row| row.kind == "artist")
        .ok_or(NOT_FOUND)?;
    let credited = [("ArtistIds", row.id.as_str()), ("Recursive", "true")];
    let albums_query = with_common(&[
        credited[0],
        credited[1],
        ("IncludeItemTypes", "MusicAlbum"),
        ("SortBy", "ProductionYear,SortName"),
        ("SortOrder", "Descending,Ascending"),
        ("Fields", ALBUM_FIELDS),
    ]);
    let top_query = with_common(&[
        credited[0],
        credited[1],
        ("IncludeItemTypes", "Audio"),
        ("SortBy", "PlayCount,SortName"),
        ("SortOrder", "Descending,Ascending"),
        ("Limit", "10"),
        ("Fields", TRACK_FIELDS),
    ]);
    let (album_items, _) = direct.items("/Items", &albums_query).await?;
    let (top_items, _) = direct.items("/Items", &top_query).await?;
    let mut artist = to_artist(&row, &direct.view(), true);
    artist["topTracks"] = Value::Array(direct.tracks(&top_items));
    artist["albums"] = Value::Array(
        rows(&album_items, "album")
            .iter()
            .map(|row| to_album(row, &direct.view()))
            .collect(),
    );
    Ok(artist)
}

pub(super) async fn liked(direct: &Direct, cursor: Option<&str>, limit: Option<&Value>) -> Result<Value, Refusal> {
    let (offset, limit) = (parse_cursor(cursor), clamp_limit(limit, 50, 200));
    let (start, size) = (offset.to_string(), limit.to_string());
    let query = with_common(&[
        ("IncludeItemTypes", "Audio"),
        ("Recursive", "true"),
        ("Filters", "IsFavorite"),
        ("SortBy", "DateCreated,SortName"),
        ("SortOrder", "Descending,Ascending"),
        ("StartIndex", &start),
        ("Limit", &size),
        ("Fields", TRACK_FIELDS),
        ("EnableTotalRecordCount", "true"),
    ]);
    let (items, total) = direct.items("/Items", &query).await?;
    let tracks = direct.tracks(&items);
    Ok(json!({ "cursor": next_cursor(offset, items.len(), total), "total": total, "items": tracks }))
}

pub(super) async fn set_favorite(direct: &Direct, id: &str, favorite: bool) -> Result<Value, Refusal> {
    if !is_jellyfin_id(id) {
        return Err(INVALID);
    }
    let id = normalize_id(id);
    let path = format!("/UserFavoriteItems/{id}");
    let request = if favorite {
        JellyfinRequest::post(path)
    } else {
        JellyfinRequest::delete(path)
    };
    direct
        .jellyfin
        .execute(request.query("userId", direct.user_id.as_str()))
        .await?;
    Ok(json!({ "jellyfinId": id, "favorite": favorite }))
}

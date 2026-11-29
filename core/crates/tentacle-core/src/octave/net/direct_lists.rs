//! En direct : l'ORDRE des listes (tri, sens, ordre personnel — ce que le
//! serveur rend sous `music.listOrder`) et les RUBRIQUES de la bibliothèque
//! (favoris des albums, artistes, playlists, et l'ordre de chacune —
//! `music.libraryFavorites`), aux formes du contrat (`musicListOrder.ts`,
//! `musicLibraryShelves.ts`) : un client n'y voit aucune différence.
//!
//! Les favoris SONT ceux de Jellyfin (`IsFavorite`), comme chez le serveur ;
//! l'ordre se garde dans les préférences du compte (`direct_docs`). Ce que le
//! direct ne fait pas : un favori HORS bibliothèque (il n'y a pas d'extension
//! sans serveur) — refusé, `octave_direct_unsupported`.

use serde_json::{Value, json};

use super::direct::{ALBUM_FIELDS, Direct, INVALID, NOT_FOUND, UNSUPPORTED, rows, with_common};
use super::direct_docs::{LISTS, SHELVES, read_doc, write_key};
use super::direct_people::set_favorite;
use super::direct_playlists;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::js;
use crate::octave::library::to_music::{to_album, to_artist};
use crate::octave::lists::list_order::{default_list_prefs, parse_list_key, parse_list_prefs};
use crate::octave::lists::shelves::{MUSIC_SHELF_SECTIONS, parse_shelf_order, parse_shelf_section};

fn prefs_value(prefs: impl serde::Serialize) -> Result<Value, Refusal> {
    serde_json::to_value(prefs).map_err(|_| INVALID)
}

/// La préférence d'ordre d'une liste ; jamais choisie : celle par défaut (`readListPrefs`).
pub(super) async fn list_prefs(context: &CoreContext, key: &str) -> Result<Value, Refusal> {
    let key = parse_list_key(&Value::from(key)).ok_or(INVALID)?;
    let lists = read_doc(context, &LISTS).await?;
    let kept = lists.get(&key).and_then(parse_list_prefs);
    prefs_value(kept.unwrap_or_else(|| default_list_prefs(&key)))
}

/// Remplace la préférence d'une liste ; rend ce qui est gardé. Une playlist
/// que le compte ne voit pas n'a pas de préférence (comme chez le serveur).
pub(super) async fn save_list_prefs(
    context: &CoreContext,
    direct: &Direct,
    key: &str,
    prefs: &Value,
) -> Result<Value, Refusal> {
    let key = parse_list_key(&Value::from(key)).ok_or(INVALID)?;
    let prefs = prefs_value(parse_list_prefs(prefs).ok_or(INVALID)?)?;
    if let Some(id) = key.strip_prefix("playlist:") {
        let item = direct.item(id, "").await?;
        if js::text(item.get("Type")) != Some("Playlist") {
            return Err(NOT_FOUND);
        }
    }
    write_key(context, &LISTS, &key, Some(prefs.clone())).await?;
    Ok(prefs)
}

/// Les éléments favoris d'un type, vus par le compte.
async fn favorites(direct: &Direct, path: &str, kind: &str, extra: &[(&str, &str)]) -> Result<Vec<Value>, Refusal> {
    let mut query = vec![("Filters", "IsFavorite"), ("Recursive", "true"), ("SortBy", "SortName")];
    query.extend_from_slice(extra);
    let (items, _) = direct.items(path, &with_common(&query)).await?;
    let view = direct.view();
    Ok(rows(&items, kind)
        .iter()
        .map(|row| match kind {
            "album" => to_album(row, &view),
            _ => to_artist(row, &view, true),
        })
        .collect())
}

/// Les favoris du compte, par rubrique, et l'ordre de chacune (`MusicLibraryShelves`).
pub(super) async fn shelves(context: &CoreContext, direct: &Direct) -> Result<Value, Refusal> {
    let albums = favorites(
        direct,
        "/Items",
        "album",
        &[("IncludeItemTypes", "MusicAlbum"), ("Fields", ALBUM_FIELDS)],
    )
    .await?;
    let artists = favorites(direct, "/Artists", "artist", &[("Fields", "ProviderIds")]).await?;
    let playlists: Vec<Value> = direct_playlists::list(direct)
        .await?
        .as_array()
        .into_iter()
        .flatten()
        .filter(|playlist| playlist["favorite"] == true)
        .map(|playlist| json!({ "kind": "library", "playlist": playlist }))
        .collect();
    let kept = read_doc(context, &SHELVES).await?;
    let order: serde_json::Map<String, Value> = MUSIC_SHELF_SECTIONS
        .iter()
        .map(|section| {
            let keys = kept
                .get(*section)
                .and_then(|keys| parse_shelf_order(&json!({ "keys": keys })))
                .unwrap_or_default();
            ((*section).to_owned(), json!(keys))
        })
        .collect();
    Ok(json!({ "albums": albums, "artists": artists, "playlists": playlists, "order": order }))
}

/// Le type Jellyfin des éléments d'une rubrique.
fn item_type(section: &str) -> &'static str {
    match section {
        "albums" => "MusicAlbum",
        "artists" => "MusicArtist",
        _ => "Playlist",
    }
}

/// Pose ou retire le favori d'un élément de la bibliothèque (`MusicShelfFavoriteRequest`).
pub(super) async fn shelf_favorite(direct: &Direct, request: &Value) -> Result<Value, Refusal> {
    let section = parse_shelf_section(request.get("section").unwrap_or(&Value::Null)).ok_or(INVALID)?;
    let favorite = request.get("favorite").and_then(Value::as_bool).ok_or(INVALID)?;
    if request.get("external").is_some_and(|external| !external.is_null()) {
        return Err(UNSUPPORTED);
    }
    let id = js::text(request.get("jellyfinId")).ok_or(INVALID)?;
    // Un identifiant d'une autre rubrique, ou que le compte ne voit pas : introuvable, rien d'écrit.
    let item = direct.item(id, "").await?;
    if js::text(item.get("Type")) != Some(item_type(section)) {
        return Err(NOT_FOUND);
    }
    let done = set_favorite(direct, id, favorite).await?;
    let id = done["jellyfinId"].as_str().unwrap_or(id);
    Ok(json!({ "section": section, "key": format!("jf:{id}"), "favorite": favorite }))
}

/// L'ordre personnel d'une rubrique ; une clé en double ne compte qu'une fois.
pub(super) async fn shelf_order(context: &CoreContext, section: &str, keys: &Value) -> Result<Value, Refusal> {
    let section = parse_shelf_section(&Value::from(section)).ok_or(INVALID)?;
    let keys = parse_shelf_order(&json!({ "keys": keys })).ok_or(INVALID)?;
    write_key(context, &SHELVES, section, Some(json!(keys))).await?;
    Ok(json!({ "section": section, "keys": keys }))
}

//! Une ligne devient le modèle du CONTRAT (`MusicTrack`, `MusicAlbum`,
//! `MusicArtist`, `MusicPlaylist`) — `model/toMusic.ts` et
//! `view/playlistViews.ts` › `toPlaylist` du serveur. Pur.
//!
//! Les pochettes : avec le serveur Tentacle, elles passent par lui
//! (`/api/music/artwork/:id`, un chemin que le client résout contre SON
//! serveur) ; en direct, par l'image de Jellyfin, en adresse ABSOLUE
//! (`<Jellyfin>/Items/:id/Images/Primary`), qui ne demande aucun jeton. Un
//! chemin nu ne suffit pas en direct : le client n'a pas de serveur Tentacle
//! contre qui le résoudre (le mobile montrait les noms des albums sans leurs
//! pochettes, 13/11). L'étiquette de l'image voyage dans l'adresse : une
//! pochette changée a une autre adresse.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::mapping::{MusicRow, RowArtist, ticks_ms};
use super::normalize_id;
use crate::net::normalize_base_url;
use crate::octave::js;
use crate::octave::keys::library_track_key;
use crate::octave::mode::paths::encode_uri_component;

/// D'où une pochette se sert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtFrom<'a> {
    /// Le serveur Tentacle : `/api/music/artwork/<élément>?tag=<étiquette>`.
    Tentacle,
    /// Jellyfin, en direct, à cette racine :
    /// `<racine>/Items/<élément>/Images/Primary?tag=<étiquette>`.
    Jellyfin { base: &'a str },
}

pub fn artwork_url(image_tag: Option<&str>, from: ArtFrom<'_>) -> Option<String> {
    let (owner, tag) = image_tag?.split_once('/')?;
    // `split("/")` : au-delà de la deuxième part, le reste est ignoré.
    let tag = tag.split('/').next().unwrap_or("");
    if owner.is_empty() || tag.is_empty() {
        return None;
    }
    let tag = encode_uri_component(tag);
    Some(match from {
        ArtFrom::Tentacle => format!("/api/music/artwork/{owner}?tag={tag}"),
        ArtFrom::Jellyfin { base } => format!("{}/Items/{owner}/Images/Primary?tag={tag}", normalize_base_url(base)),
    })
}

/// Ce qu'il faut savoir du compte pour habiller une ligne.
pub struct ViewContext<'a> {
    /// Les favoris du compte, quand ils sont tenus à part (le serveur) ;
    /// `None` : le drapeau de la ligne fait foi (Jellyfin le dit sur l'élément).
    pub favorites: Option<&'a dyn Fn(&str) -> bool>,
    /// Élément MusicArtist → MBID, pour compléter les crédits des titres.
    pub artist_mbids: Option<&'a HashMap<String, String>>,
    pub art: ArtFrom<'a>,
}

impl ViewContext<'_> {
    fn favorite(&self, row: &MusicRow) -> bool {
        match self.favorites {
            Some(favorites) => favorites(&row.id),
            None => row.favorite == Some(true),
        }
    }

    fn artist_ref(&self, artist: &RowArtist) -> (Value, Option<String>) {
        let known = artist
            .id
            .as_ref()
            .and_then(|id| self.artist_mbids.and_then(|mbids| mbids.get(id)));
        let mbid = artist.mbid.clone().or_else(|| known.cloned());
        (
            json!({ "name": artist.name, "mbid": mbid, "jellyfinId": artist.id }),
            mbid,
        )
    }
}

pub fn to_track(row: &MusicRow, ctx: &ViewContext<'_>) -> Value {
    let (artists, mbids): (Vec<Value>, Vec<Option<String>>) =
        row.artists.iter().map(|artist| ctx.artist_ref(artist)).unzip();
    let album = row
        .album_name
        .as_deref()
        .filter(|name| !name.is_empty())
        .map(|title| json!({ "title": title, "mbid": row.release_mbid, "jellyfinId": row.album_id }));
    json!({
        "key": library_track_key(&row.id),
        "jellyfinId": row.id,
        "external": null,
        "title": row.name,
        "artists": artists,
        "album": album,
        "durationMs": row.duration_ms,
        "trackNumber": row.track_number,
        "discNumber": row.disc_number,
        "year": row.year,
        "artworkUrl": artwork_url(row.image_tag.as_deref(), ctx.art),
        "mbids": {
            "recording": row.recording_mbid,
            "release": row.release_mbid,
            "releaseGroup": row.release_group_mbid,
            "artists": mbids.into_iter().flatten().collect::<Vec<_>>(),
        },
        "availability": "library",
        "format": row.format,
        "favorite": ctx.favorite(row),
    })
}

pub fn to_album(row: &MusicRow, ctx: &ViewContext<'_>) -> Value {
    json!({
        "key": format!("jf:{}", row.id),
        "jellyfinId": row.id,
        "external": null,
        "title": row.name,
        "artists": row.artists.iter().map(|artist| ctx.artist_ref(artist).0).collect::<Vec<_>>(),
        "year": row.year,
        "releaseDate": null,
        // Jellyfin ne dit pas le type de parution (album, EP, single…) : « album ».
        "kind": "album",
        "artworkUrl": artwork_url(row.image_tag.as_deref(), ctx.art),
        "trackCount": row.child_count,
        "durationMs": row.duration_ms,
        "mbids": { "release": row.release_mbid, "releaseGroup": row.release_group_mbid },
        "favorite": ctx.favorite(row),
    })
}

/// `with_favorite` : le favori de l'artiste part avec lui (`music.libraryFavorites`).
pub fn to_artist(row: &MusicRow, ctx: &ViewContext<'_>, with_favorite: bool) -> Value {
    let mut artist = json!({
        "key": format!("jf:{}", row.id),
        "jellyfinId": row.id,
        "external": null,
        "name": row.name,
        "mbid": row.artist_mbid,
        "imageUrl": artwork_url(row.image_tag.as_deref(), ctx.art),
    });
    if with_favorite {
        artist["favorite"] = Value::from(ctx.favorite(row));
    }
    artist
}

/// Une playlist de Jellyfin (`toPlaylist`). `reader_id` : lue pour un MEMBRE
/// au nom de son propriétaire (le serveur seulement) — elle n'est alors ni
/// modifiable, ni porteuse du favori de Jellyfin.
pub fn to_playlist(item: &Value, art: ArtFrom<'_>) -> Value {
    let id = normalize_id(js::text(item.get("Id")).unwrap_or(""));
    let ticks = js::present(item.get("CumulativeRunTimeTicks")).or(item.get("RunTimeTicks"));
    let tag = item
        .get("ImageTags")
        .and_then(|tags| js::text(tags.get("Primary")))
        .filter(|tag| !tag.is_empty());
    let shared_reader = js::truthy(item.get("TentacleReaderId"));
    let mut playlist = Map::new();
    playlist.insert("jellyfinId".to_owned(), Value::from(id.clone()));
    playlist.insert("name".to_owned(), Value::from(js::text(item.get("Name")).unwrap_or("")));
    playlist.insert(
        "trackCount".to_owned(),
        js::present(item.get("ChildCount"))
            .cloned()
            .unwrap_or_else(|| Value::from(0)),
    );
    playlist.insert("durationMs".to_owned(), json!(ticks_ms(ticks)));
    playlist.insert(
        "artworkUrl".to_owned(),
        json!(tag.and_then(|tag| artwork_url(Some(&format!("{id}/{tag}")), art))),
    );
    playlist.insert(
        "editable".to_owned(),
        Value::from(item.get("CanDelete") == Some(&Value::Bool(true)) && !shared_reader),
    );
    if !shared_reader {
        let favorite = item.get("UserData").and_then(|data| data.get("IsFavorite")) == Some(&Value::Bool(true));
        playlist.insert("favorite".to_owned(), Value::from(favorite));
    }
    Value::Object(playlist)
}

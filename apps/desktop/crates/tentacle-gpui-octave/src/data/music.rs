//! Ce que les pages d'Octave LISENT du moteur : la musique (`octave.music`,
//! le serveur Tentacle ou Jellyfin en direct — l'écran ne sait pas lequel),
//! rendue en modèles de vue (`models.rs`) — reprise de l'écran Dioxus (`tentacle-screens-octave/src/data.rs`). Aucune règle ici : un appel, sa
//! réponse, ou le code du refus.

use serde_json::Value;
use tentacle_client::Client;
use tentacle_client::{MusicCall, OctaveAnswer, OctaveIntent};

use super::for_you::ForYou;
use super::models::{Album, Artist, Playlist, PlaylistDetail, Track};

/// Un refus du moteur (un code d'une liste fermée), ou une réponse illisible.
pub type Outcome<T> = Result<T, String>;

pub async fn music(client: &Client, call: MusicCall) -> Outcome<Value> {
    match client.ask(OctaveIntent::Music(Box::new(call))).await {
        Ok(OctaveAnswer::Music(value)) => Ok(value),
        Ok(_) => Err("internal".to_owned()),
        Err(refused) => Err(refused.code),
    }
}

/// L'accueil (`MusicHomeResponse`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Home {
    pub recently_played: Vec<Track>,
    pub recently_added: Vec<Album>,
    pub most_played: Vec<Track>,
    pub playlists: Vec<Playlist>,
    /// Les rangées « Pour vous » (un serveur d'avant n'en envoie pas : vide).
    pub for_you: ForYou,
    /// Hors ligne seulement (l'accueil de la musique gardée) : les albums gardés…
    pub kept_albums: Vec<Album>,
    /// … et les titres gardés seuls.
    pub kept_tracks: Vec<Track>,
}

pub async fn home(client: Client) -> Outcome<Home> {
    Ok(home_of(&home_raw(&client).await?))
}

/// La réponse de l'accueil telle que le moteur la rend (le miroir du lancement la garde ainsi, L-7).
pub async fn home_raw(client: &Client) -> Outcome<Value> {
    music(client, MusicCall::Home).await
}

/// L'accueil lu dans sa réponse.
pub fn home_of(value: &Value) -> Home {
    Home {
        recently_played: Track::list(value.get("recentlyPlayed")),
        recently_added: Album::list(value.get("recentlyAdded")),
        most_played: Track::list(value.get("mostPlayed")),
        playlists: Playlist::list(value.get("playlists")),
        for_you: ForYou::read(value.get("forYou")),
        kept_albums: Album::list(value.get("keptAlbums")),
        kept_tracks: Track::list(value.get("keptTracks")),
    }
}

/// Une page d'albums et le curseur de la suivante.
pub async fn albums(
    client: Client,
    cursor: Option<String>,
    sort: &'static str,
) -> Outcome<(Vec<Album>, Option<String>)> {
    let call = MusicCall::Albums {
        cursor,
        limit: Some(Value::from(60)),
        sort: Some(sort.to_owned()),
    };
    let value = music(&client, call).await?;
    Ok((
        Album::list(value.get("items")),
        value.get("cursor").and_then(Value::as_str).map(str::to_owned),
    ))
}

pub async fn artists(client: Client, cursor: Option<String>) -> Outcome<(Vec<Artist>, Option<String>)> {
    let value = music(
        &client,
        MusicCall::Artists {
            cursor,
            limit: Some(Value::from(60)),
        },
    )
    .await?;
    Ok((
        Artist::list(value.get("items")),
        value.get("cursor").and_then(Value::as_str).map(str::to_owned),
    ))
}

/// La vue d'un élément de l'EXTENSION de musique (`ext:<extension>:<id>`) : la même forme que la bibliothèque.
async fn external_view(client: &Client, call: &str, id: &str) -> Outcome<Value> {
    let told = super::door::ask(
        client,
        serde_json::json!({ "type": "extension", "call": call, "id": id }),
    )
    .await?;
    if told.is_null() {
        Err("not_found".to_owned())
    } else {
        Ok(told)
    }
}

/// Une playlist de l'extension (`ExternalMusicPlaylistView`) : lecture seule, ses titres tels qu'elle les rend.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalPlaylistDetail {
    pub title: String,
    pub owner: Option<String>,
    pub artwork_url: Option<String>,
    pub tracks: Vec<Track>,
}

pub async fn external_playlist(client: Client, key: String) -> Outcome<ExternalPlaylistDetail> {
    let id = super::models::external_id(&key).ok_or_else(|| "not_found".to_owned())?;
    let value = external_view(&client, "playlist", id).await?;
    Ok(ExternalPlaylistDetail {
        title: value["title"].as_str().unwrap_or_default().to_owned(),
        owner: value["owner"].as_str().map(str::to_owned),
        artwork_url: value["artworkUrl"].as_str().map(str::to_owned),
        tracks: Track::list(value.get("tracks")),
    })
}

pub async fn album(client: Client, id: String) -> Outcome<Album> {
    let value = match super::models::external_id(&id) {
        Some(external) => external_view(&client, "album", external).await?,
        None => music(&client, MusicCall::Album { id }).await?,
    };
    Album::from_value(&value).ok_or_else(|| "unreadable".to_owned())
}

pub async fn artist(client: Client, id: String) -> Outcome<Artist> {
    let value = match super::models::external_id(&id) {
        Some(external) => external_view(&client, "artist", external).await?,
        None => music(&client, MusicCall::Artist { id }).await?,
    };
    Artist::from_value(&value).ok_or_else(|| "unreadable".to_owned())
}

pub async fn playlists(client: Client) -> Outcome<Vec<Playlist>> {
    let value = music(&client, MusicCall::Playlists).await?;
    Ok(Playlist::list(Some(&value)))
}

pub async fn playlist(client: Client, id: String) -> Outcome<PlaylistDetail> {
    let value = music(&client, MusicCall::Playlist { id }).await?;
    PlaylistDetail::from_value(&value).ok_or_else(|| "unreadable".to_owned())
}

/// « Titres likés », une page.
pub async fn liked(client: Client, cursor: Option<String>) -> Outcome<(Vec<Track>, Option<String>)> {
    let value = music(
        &client,
        MusicCall::Liked {
            cursor,
            limit: Some(Value::from(200)),
        },
    )
    .await?;
    Ok((
        Track::list(value.get("items")),
        value.get("cursor").and_then(Value::as_str).map(str::to_owned),
    ))
}

/// La recherche (`MusicSearchResponse`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
    pub playlists: Vec<Playlist>,
    /// La réponse telle que le moteur l'a rendue : la mise en page avec l'extension la relit
    /// (`search_external::layout`).
    pub raw: Value,
}

pub async fn search(client: Client, q: String, limit: i64) -> Outcome<Found> {
    let value = music(
        &client,
        MusicCall::Search {
            q,
            limit: Value::from(limit),
        },
    )
    .await?;
    Ok(Found {
        tracks: Track::list(value.get("tracks")),
        albums: Album::list(value.get("albums")),
        artists: Artist::list(value.get("artists")),
        playlists: Playlist::list(value.get("playlists")),
        raw: value,
    })
}

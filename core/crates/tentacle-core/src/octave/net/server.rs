//! La musique par le serveur Tentacle — les appels d'`api-client`
//! (`music/musicApi.ts`, `useMusicListOrder.ts`), à l'octet près : mêmes
//! routes, mêmes paramètres, mêmes corps. La réponse du serveur est rendue
//! telle quelle.

use serde_json::{Map, Value, json};

use super::MusicCall;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::octave::mode::paths::encode_uri_component;
use crate::session::TentacleClient;

/// Ce qu'un appel devient : méthode, chemin, paramètres, corps.
pub(super) struct ServerRequest {
    pub method: HttpMethod,
    pub path: String,
    pub query: Vec<(&'static str, String)>,
    pub body: Option<Value>,
}

fn get(path: impl Into<String>) -> ServerRequest {
    ServerRequest {
        method: HttpMethod::Get,
        path: path.into(),
        query: Vec::new(),
        body: None,
    }
}

fn write(method: HttpMethod, path: impl Into<String>, body: Option<Value>) -> ServerRequest {
    ServerRequest {
        method,
        path: path.into(),
        query: Vec::new(),
        body,
    }
}

/// `query({ … })` d'`api-client` : un paramètre nul ou vide ne part pas.
fn with_query(mut request: ServerRequest, params: [(&'static str, Option<String>); 3]) -> ServerRequest {
    request.query = params
        .into_iter()
        .filter_map(|(name, value)| value.filter(|value| !value.is_empty()).map(|value| (name, value)))
        .collect();
    request
}

/// `String(n)` pour un nombre de la porte ; rien pour autre chose.
fn number_text(value: Option<&Value>) -> Option<String> {
    let number = value?.as_number()?;
    Some(match number.as_i64() {
        Some(int) => int.to_string(),
        None => number.to_string(),
    })
}

fn at(id: &str) -> String {
    encode_uri_component(id)
}

/// La requête d'un appel — la même que celle d'`api-client`.
pub(super) fn request_of(call: &MusicCall) -> ServerRequest {
    use HttpMethod::{Delete, Patch, Post, Put};
    match call {
        MusicCall::Status => get("/api/music/status"),
        MusicCall::Search { q, limit } => with_query(
            get("/api/music/search"),
            [("q", Some(q.clone())), ("limit", number_text(Some(limit))), ("", None)],
        ),
        MusicCall::Albums { cursor, limit, sort } => with_query(
            get("/api/music/albums"),
            [
                ("cursor", cursor.clone()),
                ("limit", number_text(limit.as_ref())),
                ("sort", sort.clone()),
            ],
        ),
        MusicCall::Album { id } => get(format!("/api/music/albums/{}", at(id))),
        MusicCall::Artists { cursor, limit } => with_query(
            get("/api/music/artists"),
            [
                ("cursor", cursor.clone()),
                ("limit", number_text(limit.as_ref())),
                ("", None),
            ],
        ),
        MusicCall::Artist { id } => get(format!("/api/music/artists/{}", at(id))),
        MusicCall::Home => get("/api/music/home"),
        MusicCall::Liked { cursor, limit } => with_query(
            get("/api/music/liked"),
            [
                ("cursor", cursor.clone()),
                ("limit", number_text(limit.as_ref())),
                ("", None),
            ],
        ),
        MusicCall::SetFavorite { id, favorite } => write(
            Put,
            format!("/api/music/favorite/{}", at(id)),
            Some(json!({ "favorite": favorite })),
        ),
        MusicCall::Playlists => get("/api/music/playlists"),
        MusicCall::CreatePlaylist { name, item_ids } => write(
            Post,
            "/api/music/playlists",
            Some(json!({ "name": name, "itemIds": item_ids })),
        ),
        // La copie est composée par le cœur (`duplicate.rs`) et n'arrive jamais ici : sa lecture, par défaut.
        MusicCall::Playlist { id } | MusicCall::DuplicatePlaylist { id, .. } => {
            get(format!("/api/music/playlists/{}", at(id)))
        }
        MusicCall::UpdatePlaylist { id, name, description } => {
            let mut change = Map::new();
            if let Some(name) = name {
                change.insert("name".to_owned(), Value::from(name.as_str()));
            }
            if let Some(description) = description {
                change.insert("description".to_owned(), Value::from(description.as_str()));
            }
            write(
                Patch,
                format!("/api/music/playlists/{}", at(id)),
                Some(Value::Object(change)),
            )
        }
        MusicCall::DeletePlaylist { id } => write(Delete, format!("/api/music/playlists/{}", at(id)), None),
        MusicCall::SetPlaylistNewTracks { id, place } => write(
            Put,
            format!("/api/music/playlists/{}/new-tracks", at(id)),
            Some(json!({ "place": place })),
        ),
        MusicCall::InsertEntries {
            id,
            item_ids,
            position,
            place,
        } => {
            let mut body = Map::new();
            body.insert("itemIds".to_owned(), json!(item_ids));
            // `JSON.stringify` : une position absente ne part pas.
            if let Some(position) = position {
                body.insert("position".to_owned(), crate::octave::js::number(*position));
            }
            if let Some(place) = place {
                body.insert("place".to_owned(), json!(place));
            }
            write(
                Post,
                format!("/api/music/playlists/{}/entries", at(id)),
                Some(Value::Object(body)),
            )
        }
        MusicCall::MoveEntry { id, entry_id, position } => write(
            Patch,
            format!("/api/music/playlists/{}/entries/{}", at(id), at(entry_id)),
            Some(json!({ "position": crate::octave::js::number(*position) })),
        ),
        MusicCall::RemoveEntry { id, entry_id } => write(
            Delete,
            format!("/api/music/playlists/{}/entries/{}", at(id), at(entry_id)),
            None,
        ),
        MusicCall::ReorderPlaylist { id, entry_ids } => write(
            Put,
            format!("/api/music/playlists/{}/order", at(id)),
            Some(json!({ "entryIds": entry_ids })),
        ),
        MusicCall::ListPrefs { key } => get(format!("/api/music/lists/{}/prefs", at(key))),
        MusicCall::SaveListPrefs { key, prefs } => {
            write(Put, format!("/api/music/lists/{}/prefs", at(key)), Some(prefs.clone()))
        }
        MusicCall::Shelves => get("/api/music/library/shelves"),
        MusicCall::ShelfFavorite { request } => write(Put, "/api/music/library/favorite", Some(request.clone())),
        MusicCall::ShelfOrder { section, keys } => write(
            Put,
            format!("/api/music/library/order/{}", at(section)),
            Some(json!({ "keys": keys })),
        ),
        MusicCall::OfflinePlan { ids } => write(Post, "/api/music/offline/plan", Some(json!({ "ids": ids }))),
        MusicCall::PlaylistShare { id, op } => {
            let path = format!("/api/music/playlists/{}/share", at(id));
            match op.as_str() {
                "create" => write(Post, path, None),
                "revoke" => write(Delete, path, None),
                _ => get(path),
            }
        }
        MusicCall::PlaylistMembers { id } => get(format!("/api/music/playlists/{}/members", at(id))),
        MusicCall::SetPlaylistMember { id, user_id, right } => write(
            Put,
            format!("/api/music/playlists/{}/members", at(id)),
            Some(json!({ "userId": user_id, "right": right })),
        ),
        MusicCall::RemovePlaylistMember { id, user_id } => write(
            Delete,
            format!("/api/music/playlists/{}/members/{}", at(id), at(user_id)),
            None,
        ),
        MusicCall::LeavePlaylist { id } => write(Delete, format!("/api/music/playlists/{}/membership", at(id)), None),
        MusicCall::PlaylistMemberCandidates => get("/api/music/playlist-members/candidates"),
        MusicCall::Suggestions { body } => write(Post, "/api/music/suggestions", Some(body.clone())),
        MusicCall::Enrich {
            id,
            op,
            enabled,
            suggestion_id,
        } => {
            let base = format!("/api/music/playlists/{}/enrich", at(id));
            let one = |tail: &str| {
                format!(
                    "{base}/suggestions/{}{tail}",
                    at(suggestion_id.as_deref().unwrap_or(""))
                )
            };
            match op.as_str() {
                "set" => write(Put, base, Some(json!({ "enabled": enabled.unwrap_or(false) }))),
                "refresh" => write(Post, format!("{base}/refresh"), None),
                "remove" => write(Delete, one(""), None),
                "block" => write(Post, one("/block"), None),
                _ => get(base),
            }
        }
        MusicCall::ByMbid { recordings } => {
            write(Post, "/api/music/by-mbid", Some(json!({ "recordings": recordings })))
        }
        MusicCall::Match { request } => write(Post, "/api/music/match", Some(request.clone())),
        MusicCall::SearchHistory => get("/api/music/search-history"),
        MusicCall::SearchHistoryAdd { body } => write(Post, "/api/music/search-history", Some(body.clone())),
        MusicCall::SearchHistoryForget { body } => write(Post, "/api/music/search-history/forget", Some(body.clone())),
        MusicCall::Source { id } => get(format!("/api/music/source/{}", at(id))),
        MusicCall::Playback {
            item_id,
            position_ms,
            event,
            completed,
        } => {
            let mut report = Map::new();
            report.insert("itemId".to_owned(), Value::from(item_id.as_str()));
            report.insert("positionMs".to_owned(), crate::octave::js::number(*position_ms));
            report.insert("event".to_owned(), Value::from(event.as_str()));
            if let Some(completed) = completed {
                report.insert("completed".to_owned(), Value::from(*completed));
            }
            write(Post, "/api/music/playback", Some(Value::Object(report)))
        }
    }
}

pub(super) async fn run(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    send(&context.tentacle()?, &call).await
}

pub(super) async fn send(client: &TentacleClient, call: &MusicCall) -> Result<Value, Refusal> {
    let wanted = request_of(call);
    let query: Vec<(&str, &str)> = wanted
        .query
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let mut request = client.request(wanted.method, &wanted.path, &query);
    if let Some(body) = &wanted.body {
        request = request.json(body);
    }
    let response = client.send(request, &wanted.path).await?;
    // Une réponse sans corps (204) : rien à rendre, et ce n'est pas une erreur.
    if response.body.is_empty() {
        return Ok(Value::Null);
    }
    response.json::<Value>().ok_or(Refusal("server_unreadable"))
}

//! DUPLIQUER une playlist — `api-client` › `duplicateInBatches` : une playlist
//! NEUVE du compte, avec les titres de la bibliothèque dans le même ordre
//! (création puis ajouts à la fin, par lots de 500 : la création et l'ajout n'en
//! acceptent pas plus). Les entrées en attente d'une extension ne se copient
//! pas. Composé par le cœur : l'écran ne demande qu'une chose.

use serde_json::Value;

use super::{MusicCall, MusicProvider, dispatch};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Un lot d'identifiants par requête.
const DUPLICATE_BATCH: usize = 500;

/// Les titres de la bibliothèque d'un détail de playlist, dans l'ordre, une fois chacun.
fn library_ids(detail: &Value) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let entries = detail.get("entries").and_then(Value::as_array);
    for id in entries
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("track")?.get("jellyfinId")?.as_str())
    {
        if !ids.iter().any(|known| known == id) {
            ids.push(id.to_owned());
        }
    }
    ids
}

pub(super) async fn duplicate_playlist(
    context: &CoreContext,
    provider: MusicProvider,
    id: &str,
    name: &str,
) -> Result<Value, Refusal> {
    let source = dispatch(context, provider, MusicCall::Playlist { id: id.to_owned() }).await?;
    let ids = library_ids(&source);
    let mut batches = ids.chunks(DUPLICATE_BATCH);
    let first = batches.next().map(<[String]>::to_vec).unwrap_or_default();
    let create = MusicCall::CreatePlaylist {
        name: name.to_owned(),
        item_ids: first,
    };
    let mut detail = dispatch(context, provider, create).await?;
    let created = detail
        .get("jellyfinId")
        .and_then(Value::as_str)
        .ok_or(Refusal("octave_unavailable"))?
        .to_owned();
    for batch in batches {
        let insert = MusicCall::InsertEntries {
            id: created.clone(),
            item_ids: batch.to_vec(),
            position: None,
            place: None,
        };
        detail = dispatch(context, provider, insert).await?;
    }
    Ok(detail)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::library_ids;
    use crate::host::HttpMethod;
    use crate::host::testing::{TestHost, json_response};
    use crate::octave::net::tests::music;

    #[test]
    fn only_the_library_tracks_are_copied_once_each_in_order() {
        let detail = json!({ "entries": [
            { "track": { "jellyfinId": "b" } }, { "track": { "jellyfinId": null, "key": "ext:x:1" } },
            { "track": { "jellyfinId": "a" } }, { "track": { "jellyfinId": "b" } } ] });
        assert_eq!(library_ids(&detail), ["b", "a"]);
        assert!(library_ids(&json!({})).is_empty());
    }

    #[test]
    fn a_long_playlist_is_created_then_filled_by_batches() {
        let host = TestHost::with_server_session();
        host.http.json(
            HttpMethod::Get,
            "/api/config",
            200,
            &json!({ "version": "1.50.0" }).to_string(),
        );
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        let entries: Vec<Value> = (0..1_203)
            .map(|index| json!({ "entryId": format!("e{index}"), "track": { "jellyfinId": format!("t{index}") } }))
            .collect();
        let source = json!({ "jellyfinId": "src", "name": "Nuit", "entries": entries }).to_string();
        host.http.handle(move |request| {
            let path = crate::host::testing::path_and_query(&request.url);
            match (request.method, path) {
                (HttpMethod::Get, "/api/music/playlists/src") => Some(Ok(json_response(200, &source))),
                (HttpMethod::Post, "/api/music/playlists") => {
                    Some(Ok(json_response(200, r#"{"jellyfinId":"copy","name":"Nuit (copie)"}"#)))
                }
                (HttpMethod::Post, "/api/music/playlists/copy/entries") => {
                    Some(Ok(json_response(200, r#"{"jellyfinId":"copy","filled":true}"#)))
                }
                _ => None,
            }
        });
        let reply = music(
            &host,
            json!({ "call": "duplicatePlaylist", "id": "src", "name": "Nuit (copie)" }),
        );
        assert_eq!(reply["data"], json!({ "jellyfinId": "copy", "filled": true }));
        let sent: Vec<(String, usize)> = host
            .http
            .requests()
            .iter()
            .filter(|request| request.method == HttpMethod::Post && request.url.contains("/api/music/playlists"))
            .map(|request| {
                let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).unwrap();
                let ids = body["itemIds"].as_array().map_or(0, Vec::len);
                (crate::host::testing::path_and_query(&request.url).to_owned(), ids)
            })
            .collect();
        assert_eq!(
            sent,
            [
                ("/api/music/playlists".to_owned(), 500),
                ("/api/music/playlists/copy/entries".to_owned(), 500),
                ("/api/music/playlists/copy/entries".to_owned(), 203),
            ]
        );
    }
}

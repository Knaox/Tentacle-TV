//! Le réseau d'Octave EN DIRECT, hors ligne : ce que le cœur fait des réponses
//! de Jellyfin (`core/contract/jellyfin/music_*.json`).

use serde_json::{Value, json};

use crate::host::testing::{
    FakeAnswer, TEST_JELLYFIN_URL, TEST_TOKEN, TEST_USER_ID, TestHost, json_response, path_and_query,
};
use crate::host::{HttpMethod, HttpRequest};

pub(super) fn music(host: &TestHost, call: Value) -> Value {
    let mut intent = call;
    intent["domain"] = json!("octave");
    intent["type"] = json!("music");
    host.ask(intent)
}

/// Un paramètre de l'adresse d'une requête (les valeurs des tests ne s'échappent pas).
pub(super) fn param(request: &HttpRequest, name: &str) -> Option<String> {
    let (_, query) = request.url.split_once('?')?;
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.replace("%2C", ","))
}

pub(super) fn ok(body: Value) -> Option<FakeAnswer> {
    Some(Ok(json_response(200, &body.to_string())))
}

#[test]
fn in_direct_mode_the_status_names_the_music_library_and_its_provider() {
    let host = TestHost::with_direct_session();
    host.http.replay("jellyfin/music_user_views.ok.json");
    host.http.json(
        HttpMethod::Get,
        "/Items",
        200,
        r#"{"Items":[],"TotalRecordCount":4321,"StartIndex":0}"#,
    );
    let status = music(&host, json!({ "call": "status" }));
    assert_eq!(
        status["data"],
        json!({ "available": true, "libraryId": "33333333333333333333333333333333", "indexReady": true, "trackCount": 4321, "provider": "jellyfin" })
    );
    let count = host.http.last().unwrap();
    assert!(count.url.starts_with(TEST_JELLYFIN_URL));
    assert_eq!(param(&count, "userId").as_deref(), Some(TEST_USER_ID));
    assert_eq!(param(&count, "IncludeItemTypes").as_deref(), Some("Audio"));
    assert_eq!(param(&count, "Limit").as_deref(), Some("0"));
}

#[test]
fn in_direct_mode_a_page_of_albums_has_the_shape_of_the_contract() {
    let host = TestHost::with_direct_session();
    host.http.replay("jellyfin/music_albums_page.ok.json");
    let page = music(
        &host,
        json!({ "call": "albums", "cursor": "1e", "limit": 50, "sort": "year" }),
    );
    let sent = host.http.last().unwrap();
    assert_eq!(param(&sent, "StartIndex").as_deref(), Some("50"));
    assert_eq!(param(&sent, "Limit").as_deref(), Some("50"));
    assert_eq!(param(&sent, "SortBy").as_deref(), Some("ProductionYear,SortName"));
    assert_eq!(param(&sent, "SortOrder").as_deref(), Some("Descending,Ascending"));
    assert_eq!(page["data"]["total"], 120);
    assert_eq!(page["data"]["cursor"], "2s", "la page suivante commence au rang 100");
    assert_eq!(
        page["data"]["items"][0],
        json!({
            "key": "jf:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "jellyfinId": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "external": null, "title": "Les étés",
            "artists": [{ "name": "Joe", "mbid": null, "jellyfinId": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" }], "year": 1975, "releaseDate": null, "kind": "album",
            "artworkUrl": format!("{TEST_JELLYFIN_URL}/Items/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/Images/Primary?tag=pochette1"), "trackCount": 12, "durationMs": 2_400_000,
            "mbids": { "release": "00000002-0000-4000-8000-000000000002", "releaseGroup": "00000003-0000-4000-8000-000000000003" }, "favorite": true,
        })
    );
    assert_eq!(page["data"]["items"][1]["artworkUrl"], Value::Null);
    assert_eq!(page["data"]["items"][1]["favorite"], false);
}

#[test]
fn in_direct_mode_an_album_comes_with_its_tracks_a_favorite_is_written_and_a_track_has_its_source() {
    let host = TestHost::with_direct_session();
    let album = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    host.http.json(
        HttpMethod::Get,
        "/Items/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        200,
        &json!({ "Id": album, "Type": "MusicAlbum", "Name": "Les étés", "ChildCount": 12, "RunTimeTicks": 1, "Overview": "  Ligne 1\r\nLigne 2  ", "UserData": { "IsFavorite": false } }).to_string(),
    );
    host.http.replay("jellyfin/music_album_tracks.ok.json");
    let detail = music(&host, json!({ "call": "album", "id": album }));
    let data = &detail["data"];
    assert_eq!(
        data["trackCount"], 2,
        "les titres VUS par le compte, pas le compte de Jellyfin"
    );
    assert_eq!(data["durationMs"], 180_000 + 271_235);
    assert_eq!(data["description"], "Ligne 1\nLigne 2");
    assert_eq!(data["tracks"][0]["format"]["lossless"], true);
    assert_eq!(data["tracks"][0]["favorite"], true);
    assert_eq!(
        data["tracks"][1]["artworkUrl"],
        format!("{TEST_JELLYFIN_URL}/Items/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/Images/Primary?tag=pochette1"),
        "la pochette de l'album, prise par le titre qui n'en a pas à lui"
    );
    assert_eq!(
        param(&host.http.last().unwrap(), "SortBy").as_deref(),
        Some("ParentIndexNumber,IndexNumber,SortName")
    );

    let track = "d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1";
    host.http
        .json(HttpMethod::Post, &format!("/UserFavoriteItems/{track}"), 200, "{}");
    host.http
        .json(HttpMethod::Delete, &format!("/UserFavoriteItems/{track}"), 200, "{}");
    let liked = music(
        &host,
        json!({ "call": "setFavorite", "id": track.to_uppercase(), "favorite": true }),
    );
    assert_eq!(liked["data"], json!({ "jellyfinId": track, "favorite": true }));
    assert_eq!(host.http.last().unwrap().method, HttpMethod::Post);
    music(&host, json!({ "call": "setFavorite", "id": track, "favorite": false }));
    let unliked = host.http.last().unwrap();
    assert_eq!(
        (unliked.method, path_and_query(&unliked.url)),
        (
            HttpMethod::Delete,
            format!("/UserFavoriteItems/{track}?userId={TEST_USER_ID}").as_str()
        )
    );

    host.http.handle(move |request| {
        let wanted = request.method == HttpMethod::Get && request.url.contains(&format!("/Items/{track}"));
        wanted.then(|| Ok(json_response(200, &json!({ "Id": track, "Type": "Audio", "Name": "Ouverture", "RunTimeTicks": 1_800_000_000_i64, "NormalizationGain": -6.5,
            "MediaSources": [{ "Container": "flac", "Size": 31_415_926, "MediaStreams": [{ "Type": "Audio", "Codec": "flac", "SampleRate": 44_100 }] }] }).to_string())))
    });
    let source = music(&host, json!({ "call": "source", "id": track }));
    assert_eq!(source["data"]["url"], format!("/Audio/{track}/stream?static=true"));
    assert_eq!(
        source["data"]["replayGain"],
        json!({ "trackGainDb": -6.5, "trackPeak": null, "albumGainDb": null, "albumPeak": null })
    );
    assert_eq!(
        (
            source["data"]["sizeBytes"].clone(),
            source["data"]["durationMs"].clone()
        ),
        (json!(31_415_926), json!(180_000))
    );
    assert!(
        !source["data"]["url"].as_str().unwrap().contains(TEST_TOKEN),
        "l'adresse ne porte aucun secret"
    );
}

#[test]
fn in_direct_mode_a_listen_is_reported_to_jellyfin_as_the_server_reports_it() {
    let host = TestHost::with_direct_session();
    let id = "d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1";
    host.http.handle(|request| {
        request
            .url
            .contains("/Sessions/Playing")
            .then(|| Ok(json_response(204, "")))
    });
    let base = json!({ "ItemId": id, "MediaSourceId": id, "PositionTicks": 612_340_000_i64, "PlayMethod": "DirectPlay", "CanSeek": true });
    let with = |extra: Value| {
        let mut body = base.clone();
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        body
    };
    for (event, path, body) in [
        ("start", "/Sessions/Playing", with(json!({ "IsPaused": false }))),
        (
            "progress",
            "/Sessions/Playing/Progress",
            with(json!({ "IsPaused": false, "EventName": "TimeUpdate" })),
        ),
        (
            "pause",
            "/Sessions/Playing/Progress",
            with(json!({ "IsPaused": true, "EventName": "Pause" })),
        ),
        ("stop", "/Sessions/Playing/Stopped", base.clone()),
    ] {
        let reply = music(
            &host,
            json!({ "call": "playback", "itemId": id, "positionMs": 61_234.9, "event": event }),
        );
        assert_eq!(reply["data"], json!({ "ok": true }), "{event}");
        let sent = host.http.last().unwrap();
        assert_eq!(path_and_query(&sent.url), path, "{event}");
        assert_eq!(
            serde_json::from_slice::<Value>(sent.body.as_deref().unwrap()).unwrap(),
            body,
            "{event}"
        );
    }
    let refused = music(
        &host,
        json!({ "call": "playback", "itemId": id, "positionMs": -1, "event": "start" }),
    );
    assert_eq!(refused["code"], "octave_invalid_input");
}

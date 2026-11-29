//! Les règles pures du hors ligne, éprouvées PAR LA PORTE : les cas communs
//! avec le TypeScript y passent en JSON, comme un client les enverrait.

use serde_json::{Value, json};

use crate::playback::door_testing::{addressed, ask, replay};

fn offline(kind: &'static str) -> impl Fn(&Value) -> Value {
    move |input| addressed("offline", kind, input)
}

fn wrapped(kind: &'static str, field: &'static str) -> impl Fn(&Value) -> Value {
    move |input| json!({ "domain": "offline", "type": kind, field: input })
}

#[test]
fn offline_belongs_to_the_account_of_the_device() {
    replay(
        "offline/rights.offlineOwner.cases.json",
        9,
        offline("offlineOwner"),
        Value::clone,
    );
}

#[test]
fn the_keep_right_and_what_the_session_sees_of_offline() {
    replay(
        "offline/rights.keepRight.cases.json",
        1,
        offline("keepRight"),
        Value::clone,
    );
    replay(
        "offline/rights.offlineSurface.cases.json",
        1,
        wrapped("offlineSurface", "input"),
        Value::clone,
    );
    replay(
        "offline/rights.sessionFallback.cases.json",
        1,
        wrapped("sessionFallback", "input"),
        Value::clone,
    );
    replay(
        "offline/rights.pickerUnreachable.cases.json",
        1,
        wrapped("pickerUnreachableExits", "input"),
        Value::clone,
    );
}

#[test]
fn a_title_offers_the_variants_typescript_would_offer() {
    replay(
        "offline/variants.offlineVariants.cases.json",
        5,
        offline("offlineVariants"),
        |expected| expected["plan"].clone(),
    );
}

#[test]
fn an_unknown_platform_is_refused_with_a_code() {
    let reply = ask(json!({
        "domain": "offline", "type": "offlineVariants", "platform": "tizen",
        "item": { "Id": "film", "Type": "Movie" },
        "capabilities": {
            "downloads": true, "remuxDownloads": true, "lightDownloads": true, "audioConversion": true,
            "lightPresets": ["p720"],
        },
    }));
    assert_eq!(reply, json!({ "status": "refused", "code": "unknown_platform" }));
}

#[test]
fn the_local_neighbours_of_an_episode_are_those_of_typescript() {
    replay(
        "offline/catalog.localEpisodeNav.cases.json",
        4,
        offline("adjacentLocalEpisodes"),
        Value::clone,
    );
}

#[test]
fn a_kept_title_says_its_position_and_when_it_is_watched() {
    replay(
        "offline/localPlayback.progress.cases.json",
        9,
        offline("localPlaybackState"),
        |expected| expected["state"].clone(),
    );
    replay(
        "offline/localPlayback.playbackFailure.cases.json",
        1,
        offline("classifyLocalPlaybackFailure"),
        Value::clone,
    );
}

#[test]
fn wifi_only_suspends_and_resumes_like_typescript() {
    replay(
        "offline/connectivity.wifiOnly.cases.json",
        1,
        wrapped("wifiOnlyAction", "context"),
        Value::clone,
    );
}

#[test]
fn kept_titles_are_grouped_and_summed_up() {
    let entry = |id: &str, status: &str| {
        json!({
            "itemId": id, "status": status, "kind": "movie", "title": id, "seriesName": null, "seriesId": null,
            "seasonId": null, "indexNumber": null, "parentIndexNumber": null, "runtimeTicks": 72_000_000_000_i64,
            "positionTicks": 0, "played": false, "createdAt": 1_700_000_000_000_i64,
        })
    };
    let grouped = ask(json!({
        "domain": "offline", "type": "groupEntries", "entries": [entry("b", "ready"), entry("a", "ready")],
    }));
    assert_eq!(grouped["status"], "ok", "{grouped}");
    assert_eq!(grouped["data"]["groups"]["movies"].as_array().map(Vec::len), Some(2));
    assert_eq!(grouped["data"]["series"], json!([]));
    let size = ask(json!({
        "domain": "offline", "type": "estimateLightSize", "runtimeTicks": 72_000_000_000_i64, "presetId": "p720",
    }));
    assert!(size["data"].as_f64().is_some_and(|bytes| bytes > 0.0), "{size}");
    let unknown = ask(json!({ "domain": "offline", "type": "estimateLightSize", "presetId": "p720" }));
    assert_eq!(unknown["data"], Value::Null);
}

//! La note personnelle, PAR LA PORTE : en direct, gardée dans les préférences
//! du compte chez Jellyfin ; avec un serveur, confiée à ses routes `/api/ratings`.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

/// Un Jellyfin dont le rangement de préférences est tenu en mémoire.
fn direct_host_with_prefs() -> (TestHost, Rc<RefCell<Value>>) {
    let host = TestHost::with_direct_session();
    let drawer = Rc::new(RefCell::new(json!({ "Id": "tentacle", "CustomPrefs": {} })));
    let kept = drawer.clone();
    host.http.handle(move |request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle") {
            return None;
        }
        if request.method == HttpMethod::Post {
            let body = request
                .body
                .as_deref()
                .and_then(|bytes| serde_json::from_slice(bytes).ok());
            *kept.borrow_mut() = body.unwrap_or(Value::Null);
            return Some(Ok(json_response(204, "")));
        }
        Some(Ok(json_response(200, &kept.borrow().to_string())))
    });
    (host, drawer)
}

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields;
    intent["domain"] = json!("library");
    intent["type"] = json!(kind);
    host.ask(intent)
}

fn stored(drawer: &Rc<RefCell<Value>>) -> Value {
    let text = drawer.borrow()["CustomPrefs"]["tentacle.personal-ratings"].clone();
    serde_json::from_str(text.as_str().unwrap_or("null")).unwrap_or(Value::Null)
}

const MATRIX: &str = r#"{ "mediaType": "movie", "tmdbId": 603 }"#;

#[test]
fn in_direct_a_rating_is_kept_in_the_account_preferences_and_read_back() {
    let (host, drawer) = direct_host_with_prefs();
    let identity: Value = serde_json::from_str(MATRIX).unwrap();
    let reply = ask(
        &host,
        "rateItem",
        json!({ "identity": identity, "score": 8, "jellyfinItemId": "abc" }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["score"], 8.0);
    assert_eq!(
        reply["data"]["syncStatus"], "disabled",
        "rien ne part chez TMDB en direct"
    );
    assert_eq!(reply["data"]["seasonNumber"], 0.0);
    assert_eq!(stored(&drawer)["ratings"][0]["tmdbId"], 603.0);

    // Une seconde note du même titre la REMPLACE ; la plus récente passe en tête.
    let series = json!({ "mediaType": "series", "tmdbId": 1399 });
    assert_eq!(
        ask(&host, "rateItem", json!({ "identity": series, "score": 4 }))["status"],
        "ok"
    );
    assert_eq!(
        ask(&host, "rateItem", json!({ "identity": identity, "score": 10 }))["status"],
        "ok"
    );
    let list = ask(&host, "myRatings", json!({}));
    assert_eq!(list["status"], "ok", "{list}");
    let rows = list["data"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0]["tmdbId"].as_f64(), rows[0]["score"].as_f64()),
        (Some(603.0), Some(10.0))
    );

    // Retirée, elle disparaît ; retirer ce qui n'existe pas n'est pas une erreur.
    assert_eq!(
        ask(&host, "deleteRating", json!({ "identity": identity }))["status"],
        "ok"
    );
    assert_eq!(
        ask(&host, "deleteRating", json!({ "identity": identity }))["status"],
        "ok"
    );
    let rows = stored(&drawer)["ratings"].as_array().cloned().unwrap_or_default();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["mediaType"], "series");
}

#[test]
fn a_score_or_an_identity_outside_the_server_rules_is_refused() {
    let (host, _) = direct_host_with_prefs();
    for (identity, score) in [
        (json!({ "mediaType": "movie", "tmdbId": 603 }), json!(0)),
        (json!({ "mediaType": "movie", "tmdbId": 603 }), json!(11)),
        (json!({ "mediaType": "movie", "tmdbId": 603 }), json!(7.5)),
        (json!({ "mediaType": "movie", "tmdbId": -1 }), json!(5)),
        (
            json!({ "mediaType": "episode", "tmdbId": 1399, "seasonNumber": -2 }),
            json!(5),
        ),
    ] {
        let reply = ask(&host, "rateItem", json!({ "identity": identity, "score": score }));
        assert_eq!(reply["status"], "refused", "{reply}");
        assert_eq!(reply["code"], "library_rating_invalid");
    }
}

#[test]
fn with_a_server_the_ratings_go_through_its_routes() {
    let host = TestHost::with_server_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if !path.starts_with("/api/ratings") {
            return None;
        }
        let body: Value = request
            .body
            .as_deref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or(Value::Null);
        sink.borrow_mut().push((request.method, path.clone(), body));
        let entry = r#"{"id":"r1","mediaType":"movie","tmdbId":603,"jellyfinItemId":null,"seasonNumber":0,
            "episodeNumber":0,"score":6,"syncStatus":"pending","updatedAt":"2026-11-13T20:00:00.000Z"}"#;
        Some(Ok(match request.method {
            HttpMethod::Get => json_response(200, &format!("[{entry}]")),
            HttpMethod::Put => json_response(200, entry),
            _ => json_response(200, r#"{"ok":true}"#),
        }))
    });
    let identity = json!({ "mediaType": "movie", "tmdbId": 603 });
    let rated = ask(&host, "rateItem", json!({ "identity": identity, "score": 6 }));
    assert_eq!(rated["data"]["syncStatus"], "pending", "{rated}");
    assert_eq!(ask(&host, "myRatings", json!({}))["data"][0]["id"], "r1");
    assert_eq!(
        ask(&host, "deleteRating", json!({ "identity": identity }))["status"],
        "ok"
    );
    let seen = seen.borrow();
    assert_eq!(seen[0].0, HttpMethod::Put);
    assert_eq!(
        seen[0].2,
        json!({ "mediaType": "movie", "tmdbId": 603.0, "score": 6.0, "jellyfinItemId": null })
    );
    assert_eq!(
        seen[2].1,
        "/api/ratings/item?mediaType=movie&tmdbId=603&seasonNumber=0&episodeNumber=0"
    );
}

#[test]
fn the_key_normalises_season_and_episode_to_zero() {
    let host = TestHost::new();
    let reply = ask(
        &host,
        "personalKey",
        json!({ "identities": [
            { "mediaType": "movie", "tmdbId": 603 },
            { "mediaType": "episode", "tmdbId": 1399, "seasonNumber": 2, "episodeNumber": 5 }
        ] }),
    );
    assert_eq!(reply["data"], json!(["movie:603:0:0", "episode:1399:2:5"]));
}

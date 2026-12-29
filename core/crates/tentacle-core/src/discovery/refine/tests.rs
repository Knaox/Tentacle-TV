//! « Affiner », PAR LA PORTE : l'état de la séance à parité avec le
//! TypeScript, et ses échanges avec le serveur.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::parity;

#[test]
fn the_deck_matches_the_typescript_rule_step_by_step() {
    let cases = parity::load::<Value, Value>("discovery/refineReduce.cases.json");
    assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let reply =
            host.ask(json!({ "domain": "discovery", "type": "refineReduce", "actions": case.input["actions"] }));
        assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
        // `refill` est venu avec le moteur : la règle TypeScript ne le dit pas.
        let mut steps = reply["data"].clone();
        for step in steps.as_array_mut().expect("des pas") {
            let refill = step.as_object_mut().and_then(|step| step.remove("refill"));
            let state = &step["state"];
            let few = state["queue"].as_array().is_some_and(|queue| queue.len() <= 6);
            let more = state["loaded"] == false || (state["exhausted"] == false && few);
            assert_eq!(refill, Some(json!(more)), "{}", case.name);
        }
        parity::assert_same_json(&steps, &case.expected, &case.name);
    }
}

#[test]
fn with_a_server_the_session_talks_to_its_swipe_routes() {
    let host = TestHost::with_server_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if !path.starts_with("/api/swipe") {
            return None;
        }
        let body: Value = request
            .body
            .as_deref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or(Value::Null);
        sink.borrow_mut().push((request.method, path, body));
        Some(Ok(json_response(
            200,
            r#"{"cards":[],"tmdbConfigured":true,"counts":{}}"#,
        )))
    });
    let ask = |intent: Value| host.ask(intent);
    let deck =
        ask(json!({ "domain": "discovery", "type": "refineDeck", "lang": "fr-FR", "exclude": ["movie:1", "tv:2"] }));
    assert_eq!(deck["data"]["tmdbConfigured"], true, "{deck}");
    ask(
        json!({ "domain": "discovery", "type": "refineJudge", "mediaType": "movie", "tmdbId": 603, "verdict": "superlike" }),
    );
    ask(json!({ "domain": "discovery", "type": "refineUndo", "mediaType": "tv", "tmdbId": 1399 }));
    ask(
        json!({ "domain": "discovery", "type": "refineDetails", "mediaType": "movie", "tmdbId": 603, "lang": "en", "itemId": "a b" }),
    );
    let seen = seen.borrow();
    assert_eq!(seen[0].1, "/api/swipe/deck?lang=fr&limit=20&exclude=movie%3A1%2Ctv%3A2");
    assert_eq!(
        (seen[1].0, seen[1].2.clone()),
        (
            HttpMethod::Post,
            json!({ "mediaType": "movie", "tmdbId": 603.0, "verdict": "superlike" })
        )
    );
    assert_eq!(
        (seen[2].0, seen[2].1.as_str()),
        (HttpMethod::Delete, "/api/swipe/tv/1399")
    );
    assert_eq!(seen[3].1, "/api/swipe/details/movie/603?lang=en&itemId=a%20b");
}

#[test]
fn without_a_server_the_deck_comes_from_the_library_and_a_like_is_the_heart() {
    let host = TestHost::with_direct_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body = String::from_utf8(request.body.clone().unwrap_or_default()).unwrap_or_default();
        sink.borrow_mut().push((request.method, path.clone(), body));
        if path.starts_with("/DisplayPreferences/tentacle") {
            return Some(Ok(json_response(200, r#"{"Id":"tentacle","CustomPrefs":{}}"#)));
        }
        if path.starts_with(&format!("/Users/{TEST_USER_ID}/Items?")) {
            return Some(Ok(json_response(
                200,
                r#"{"Items":[
                {"Id":"a","Name":"Matrix","Type":"Movie","ProductionYear":1999,"ProviderIds":{"Tmdb":"603"},"UserData":{"Played":false}},
                {"Id":"b","Name":"Sans identité","Type":"Movie","UserData":{"Played":false}}]}"#,
            )));
        }
        path.contains("/FavoriteItems/").then(|| Ok(json_response(200, r#"{"IsFavorite":true}"#)))
    });
    let deck = host.ask(json!({ "domain": "discovery", "type": "refineDeck", "lang": "fr" }));
    assert_eq!(deck["status"], "ok", "{deck}");
    // Jamais « pas de clé TMDB » en direct : la pile dit seulement qu'elle ne sort pas de la bibliothèque.
    assert_eq!(deck["data"]["tmdbConfigured"], true);
    assert_eq!(deck["data"]["libraryOnly"], true);
    let keys: Vec<&str> = deck["data"]["cards"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|card| card["key"].as_str())
        .collect();
    assert_eq!(keys, ["movie:603"]);

    seen.borrow_mut().clear();
    let judged = host.ask(
        json!({ "domain": "discovery", "type": "refineJudge", "mediaType": "movie", "tmdbId": 603,
        "verdict": "like", "itemId": "a" }),
    );
    assert_eq!(judged["data"], true, "{judged}");
    let seen = seen.borrow();
    assert!(seen.iter().any(|(method, path, _)| *method == HttpMethod::Post
        && path.as_str() == format!("/Users/{TEST_USER_ID}/FavoriteItems/a")));
    assert!(
        seen.iter().any(|(method, path, body)| *method == HttpMethod::Post
            && path.starts_with("/DisplayPreferences/tentacle")
            && body.contains("refine-verdicts")
            && body.contains("movie:603")),
        "le verdict est gardé dans les préférences du compte"
    );
}

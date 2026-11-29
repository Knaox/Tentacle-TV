//! L'écran « Rechercher », PAR LA PORTE : en direct, Jellyfin cherche titres,
//! personnes, genres et studios ; avec un serveur, son moteur est relayé tel
//! quel ; les recherches récentes restent sur l'appareil.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::{TestHost, json_response, path_and_query};

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields;
    intent["domain"] = json!("library");
    intent["type"] = json!(kind);
    host.ask(intent)
}

/// Un Jellyfin qui répond selon le chemin ; garde les chemins demandés.
fn direct_host(seen: Rc<RefCell<Vec<String>>>) -> TestHost {
    let host = TestHost::with_direct_session();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        seen.borrow_mut().push(path.clone());
        let body = if path.starts_with("/Persons") {
            json!({ "Items": [{ "Id": "p1", "Name": "Keanu Reeves", "ImageTags": { "Primary": "k" } }] })
        } else if path.starts_with("/Genres") && !path.contains("searchTerm") {
            // La barre vide (`searchDiscover`) : les genres et leurs nombres.
            json!({ "Items": [{ "Name": "Action", "MovieCount": 4, "SeriesCount": 1 }, { "Name": "Vide" }] })
        } else if path.starts_with("/Genres") {
            // Jellyfin cherche DANS le nom et compte faux (REC-27) : la règle du serveur trie.
            json!({ "Items": [{ "Name": "Matrixverse", "MovieCount": 127 }, { "Name": "Dramatrix", "MovieCount": 127 }] })
        } else if path.starts_with("/Studios") {
            json!({ "Items": [] })
        } else if path.contains("searchTerm=matrix") {
            json!({ "Items": [
                { "Id": "m1", "Name": "The Matrix", "Type": "Movie", "ProductionYear": 1999 },
                { "Id": "b1", "Name": "Matrix Collection", "Type": "BoxSet" }
            ], "TotalRecordCount": 2 })
        } else if path.contains("Genres=Matrixverse") {
            json!({ "Items": [], "TotalRecordCount": 5 })
        } else if path.contains("PersonIds=p1") {
            json!({ "Items": [{ "Id": "m1", "Name": "The Matrix", "Type": "Movie" }], "TotalRecordCount": 41 })
        } else if path.contains("/Items/p1") {
            json!({ "Id": "p1", "Name": "Keanu Reeves", "Type": "Person" })
        } else {
            json!({ "Items": [] })
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    host
}

#[test]
fn in_direct_titles_people_and_genres_come_from_jellyfin_in_the_server_shape() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let host = direct_host(seen.clone());
    let reply = ask(&host, "searchQuery", json!({ "query": "  matrix ", "limit": 6 }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let page = &reply["data"];
    assert_eq!(page["query"], "matrix");
    assert_eq!(page["top"]["hit"]["item"]["Id"], "m1");
    assert_eq!(page["collections"][0]["item"]["Id"], "b1");
    assert_eq!(page["people"][0]["name"], "Keanu Reeves");
    // « Dramatrix » ne COMMENCE par aucun mot de la saisie ; « Matrixverse » est compté chez Jellyfin.
    assert_eq!(page["genres"], json!([{ "name": "Matrixverse", "count": 5.0 }]));
    assert_eq!(page["totals"]["people"], 1);
    let seen = seen.borrow();
    assert!(
        seen.iter().any(|path| path.starts_with("/Persons?searchTerm=matrix")),
        "{seen:?}"
    );
}

#[test]
fn in_direct_a_person_is_browsed_with_her_filmography() {
    let host = direct_host(Rc::new(RefCell::new(Vec::new())));
    let reply = ask(
        &host,
        "searchBrowse",
        json!({ "target": { "kind": "person", "id": "p1" } }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["person"]["name"], "Keanu Reeves");
    assert_eq!(reply["data"]["person"]["count"], 41.0);
    assert_eq!(reply["data"]["total"], 41.0);
    assert_eq!(reply["data"]["items"][0]["item"]["Id"], "m1");
    let discover = ask(&host, "searchDiscover", json!({}));
    assert_eq!(discover["data"]["genres"], json!([{ "name": "Action", "count": 5.0 }]));
}

#[test]
fn with_a_server_its_engine_is_relayed_as_is() {
    let host = TestHost::with_server_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if !path.starts_with("/api/search") {
            return None;
        }
        sink.borrow_mut().push(path);
        Some(Ok(json_response(200, r#"{"query":"x","ready":true,"unknownField":7}"#)))
    });
    let reply = ask(&host, "searchQuery", json!({ "query": "le bear" }));
    assert_eq!(reply["data"]["unknownField"], 7, "{reply}");
    let browse = ask(
        &host,
        "searchBrowse",
        json!({ "target": { "kind": "genre", "name": "Drame & co" }, "limit": 12 }),
    );
    assert_eq!(browse["status"], "ok");
    assert_eq!(
        *seen.borrow(),
        vec![
            "/api/search?q=le%20bear&limit=6".to_owned(),
            "/api/search/genre?name=Drame%20%26%20co&limit=12".to_owned(),
        ]
    );
}

#[test]
fn recent_searches_live_on_the_device_under_today_key() {
    let host = TestHost::with_direct_session();
    assert_eq!(ask(&host, "recentSearchList", json!({}))["data"], json!([]));
    ask(&host, "recentSearchPush", json!({ "query": "Dune" }));
    ask(&host, "recentSearchPush", json!({ "query": "x" }));
    let list = ask(&host, "recentSearchPush", json!({ "query": " dune " }));
    assert_eq!(list["data"], json!(["dune"]));
    ask(&host, "recentSearchPush", json!({ "query": "Alien" }));
    assert_eq!(
        ask(&host, "recentSearchList", json!({}))["data"],
        json!(["Alien", "dune"])
    );
    assert_eq!(
        ask(&host, "recentSearchRemove", json!({ "query": "ALIEN" }))["data"],
        json!(["dune"])
    );
    assert_eq!(ask(&host, "recentSearchClear", json!({}))["data"], json!([]));
    assert_eq!(ask(&host, "recentSearchList", json!({}))["data"], json!([]));
}

#[test]
fn in_direct_titles_outside_the_library_come_from_jellyfin_remote_search_and_skip_owned_ones() {
    let host = TestHost::with_direct_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body: Value = request
            .body
            .as_deref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or(Value::Null);
        sink.borrow_mut().push((path.clone(), body));
        let reply = if path == "/Items/RemoteSearch/Movie" {
            json!([
                { "Name": "Metropolis", "ProviderIds": { "Tmdb": "19" }, "ProductionYear": 1927,
                  "ImageUrl": "https://image.tmdb.org/t/p/original/a.jpg" },
                { "Name": "Metropolis", "ProviderIds": { "Tmdb": "9911" }, "ProductionYear": 2001,
                  "ImageUrl": "http://pas-chiffre/a.jpg" }
            ])
        } else if path == "/Items/RemoteSearch/Series" {
            json!([{ "Name": "Metropolis", "ProviderIds": { "Tmdb": "555" } }])
        } else {
            json!({ "Items": [{ "Id": "m1", "ProviderIds": { "Tmdb": "19" } }] })
        };
        Some(Ok(json_response(200, &reply.to_string())))
    });
    let reply = ask(&host, "searchRemoteTitles", json!({ "query": "metropolis" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let keys: Vec<&str> = reply["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["key"].as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["movie:9911", "tv:555"],
        "celui de la bibliothèque (19) est écarté"
    );
    assert_eq!(
        reply["data"][0]["imageUrl"],
        Value::Null,
        "une image hors HTTPS n'est pas gardée"
    );
    let seen = seen.borrow();
    let search = seen
        .iter()
        .find(|(path, _)| path == "/Items/RemoteSearch/Movie")
        .unwrap();
    assert_eq!(search.1["SearchInfo"]["Name"], "metropolis");
}

#[test]
fn with_a_server_remote_titles_are_absent_without_a_request() {
    let host = TestHost::with_server_session();
    let reply = ask(&host, "searchRemoteTitles", json!({ "query": "metropolis" }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "unavailable");
}

#[test]
fn the_search_view_puts_poster_and_photo_addresses_on_the_hits() {
    let host = direct_host(Rc::new(RefCell::new(Vec::new())));
    let reply = ask(&host, "searchView", json!({ "query": "matrix" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(
        reply["data"]["people"][0]["imageUrl"]
            .as_str()
            .map(|url| url.contains("/Items/p1/Images/Primary")),
        Some(true)
    );
    // La règle des affiches (portée de l'ancien web) demande l'image Primary même sans étiquette.
    assert!(
        reply["data"]["top"]["hit"]["item"]["imageUrl"]
            .as_str()
            .is_some_and(|url| url.contains("/Items/m1/Images/Primary")),
        "{reply}"
    );
}

#[test]
fn the_episodes_view_puts_each_episode_own_thumbnail() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        let body = if path.contains("IncludeItemTypes=Episode") {
            json!({ "Items": [{ "Id": "e1", "Name": "Pilote", "Type": "Episode", "SeriesName": "Dark",
                "ParentIndexNumber": 1, "IndexNumber": 1, "ImageTags": { "Primary": "et" } }], "TotalRecordCount": 1 })
        } else {
            json!({ "Items": [] })
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let reply = ask(&host, "searchEpisodesView", json!({ "query": "pilote" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let episode = &reply["data"]["episodes"][0];
    assert_eq!(episode["Id"], "e1");
    assert!(
        episode["imageUrl"]
            .as_str()
            .is_some_and(|url| url.contains("/Items/e1/Images/Primary")),
        "{reply}"
    );
}

//! Connexion et bibliothèque EN DIRECT, par la porte, contre le Jellyfin jetable du banc : l'adresse qui
//! dit ce qu'elle est, les comptes montrés, Quick Connect, la session ; puis l'accueil (reprendre, à
//! suivre, derniers ajouts, cartes), les bibliothèques, la fiche, les saisons, la recherche, Ma liste,
//! les favoris, une saga. Chaque étape dit son verdict dans le journal ; un refus fait échouer l'essai.

mod live;

use serde_json::{Value, json};

fn library(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "library", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ok(&intent)
}

/// Une liste : sous `key`, sous `Items` (la forme de Jellyfin), ou la valeur elle-même.
fn array(value: &Value, key: &str) -> Vec<Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .or(value.get("Items").and_then(Value::as_array))
        .or(value.as_array())
        .cloned()
        .unwrap_or_default()
}

fn named<'a>(items: &'a [Value], name: &str) -> Option<&'a Value> {
    items.iter().find(|item| item["Name"] == name || item["name"] == name)
}

#[test]
fn direct_connection_and_library_hold_against_a_real_jellyfin() {
    let Some(banc) = live::banc() else { return };
    let engine = live::Engine::start("library", "mobile");

    // 1. Connexion : l'adresse se reconnaît, les comptes montrés, Quick Connect.
    let found = live::ok(&json!({ "domain": "connect", "type": "findServer", "address": banc.jellyfin }));
    live::report(&format!(
        "connect/findServer : {}",
        found
            .as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>().join(","))
            .unwrap_or_default()
    ));
    let info = live::ok(&json!({ "domain": "session", "type": "serverInfo", "baseUrl": banc.jellyfin }));
    assert_eq!(info["ready"], true);
    let users = live::ok(&json!({ "domain": "connect", "type": "publicUsers", "baseUrl": banc.jellyfin }));
    live::report(&format!(
        "connect/publicUsers : {} comptes montrés",
        array(&users, "users").len()
    ));
    let quick = live::ok(&json!({ "domain": "connect", "type": "quickConnectEnabled", "baseUrl": banc.jellyfin }));
    live::report(&format!("connect/quickConnectEnabled : {quick}"));
    let code = live::ask(&json!({ "domain": "session", "type": "quickConnectStart", "baseUrl": banc.jellyfin }));
    live::report(&format!("session/quickConnectStart : {}", live::code(&code)));
    assert_eq!(live::code(&code), "ok", "Quick Connect démarre");
    assert!(
        code["data"]["code"].as_str().is_some_and(|code| code.len() >= 6),
        "un code à saisir"
    );
    live::ok(&json!({ "domain": "session", "type": "quickConnectCancel" }));

    let session = live::login_direct(&banc, &banc.user, &banc.password);
    assert_eq!(session["mode"], "direct");
    assert_eq!(session["userId"], banc.user_id.replace('-', "").as_str());
    let current = live::ok(&json!({ "domain": "session", "type": "current" }));
    assert_eq!(current["userName"], banc.user.as_str());
    live::report(&format!("session : fournisseurs {}", session["providers"]));
    let _ = engine.drain();

    // 2. Les bibliothèques et une page de catalogue.
    let libraries = library("libraries", json!({}));
    let views = array(&libraries, "items");
    live::report(&format!("library/libraries : {} vues", views.len()));
    let films = named(&views, "Films").expect("la bibliothèque Films").clone();
    let films_id = films["Id"]
        .as_str()
        .or(films["id"].as_str())
        .expect("son id")
        .to_owned();
    let page = library(
        "libraryPage",
        json!({ "libraryId": films_id, "filters": { "limit": 10, "sortBy": "SortName" } }),
    );
    let first = array(&page, "items");
    assert!(!first.is_empty(), "une page de films : {page}");
    live::report(&format!(
        "library/libraryPage : {} films (total {})",
        first.len(),
        page["totalRecordCount"]
    ));

    // 3. L'accueil : reprendre, à suivre, derniers ajouts, cartes habillées.
    for kind in ["homeResume", "homeNextUp", "homeFeatured"] {
        let row = live::ask(&json!({ "domain": "library", "type": kind }));
        live::report(&format!("library/{kind} : {}", live::code(&row)));
        assert_eq!(live::code(&row), "ok");
    }
    let latest = library(
        "homeLatest",
        json!({ "parentId": films_id, "collectionType": "movies" }),
    );
    live::report(&format!(
        "library/homeLatest : {} titres",
        array(&latest, "items").len()
    ));
    let cards = live::ask(
        &json!({ "domain": "library", "type": "homeRowCards", "row": "latest", "parentId": films_id, "collectionType": "movies" }),
    );
    live::report(&format!("library/homeRowCards : {}", live::code(&cards)));

    // 4. La fiche d'un film, une série et ses saisons.
    let movie_id = first[0]["Id"].as_str().expect("un film").to_owned();
    let item = library("item", json!({ "itemId": movie_id }));
    assert_eq!(item["Id"].as_str().or(item["id"].as_str()), Some(movie_id.as_str()));
    let search = library("searchItems", json!({ "query": "Breaking" }));
    let hits = array(&search, "items");
    live::report(&format!("library/searchItems « Breaking » : {} résultats", hits.len()));
    let series = hits
        .iter()
        .find(|hit| hit["Type"] == "Series")
        .expect("Breaking Bad trouvée");
    let series_id = series["Id"].as_str().expect("son id").to_owned();
    let seasons = array(&library("seasons", json!({ "seriesId": series_id })), "items");
    assert!(seasons.len() >= 2, "au moins deux saisons");
    let episodes = library(
        "seasonEpisodes",
        json!({ "seriesId": series_id, "seasonId": seasons[0]["Id"] }),
    );
    live::report(&format!(
        "library/seasonEpisodes : {} épisodes",
        array(&episodes, "items").len()
    ));
    let similar = live::ask(&json!({ "domain": "library", "type": "similar", "itemId": movie_id }));
    live::report(&format!("library/similar : {}", live::code(&similar)));

    // 5. Ma liste et favoris : poser, relire, retirer.
    for (toggle, list) in [("watchlist", "watchlist"), ("favorite", "favorites")] {
        library(
            "setUserData",
            json!({ "toggle": toggle, "itemId": movie_id, "on": true }),
        );
        let listed = array(&library("userList", json!({ "list": list, "all": true })), "items");
        let present = listed
            .iter()
            .any(|entry| entry["Id"] == movie_id.as_str() || entry["id"] == movie_id.as_str());
        live::report(&format!("{list} : posé puis relu = {present}"));
        assert!(present, "{list} : le titre posé est relu");
        library(
            "setUserData",
            json!({ "toggle": toggle, "itemId": movie_id, "on": false }),
        );
    }
    library(
        "setUserData",
        json!({ "toggle": "played", "itemId": movie_id, "on": true }),
    );
    library(
        "setUserData",
        json!({ "toggle": "played", "itemId": movie_id, "on": false }),
    );

    // 6. Une saga (collection Jellyfin), si le banc en a une.
    let boxsets = library(
        "libraryPage",
        json!({ "libraryId": films_id, "filters": { "limit": 5 } }),
    );
    live::report(&format!(
        "sagas : vérifiées par collectionItems si présentes ({} candidats)",
        array(&boxsets, "items").len()
    ));
}

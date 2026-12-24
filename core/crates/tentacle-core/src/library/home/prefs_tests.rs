//! La mise en page de l'accueil du compte, PAR LA PORTE, dans les deux modes.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("library");
    host.ask(intent)
}

fn keys(rows: &Value) -> Vec<&str> {
    rows.as_array()
        .map(|rows| rows.iter().filter_map(|row| row["key"].as_str()).collect())
        .unwrap_or_default()
}

const VIEWS: &str = r#"{"Items":[{"Id":"films","Name":"Films","CollectionType":"movies"},{"Id":"series","Name":"Séries","CollectionType":"tvshows"}]}"#;

/// Un Jellyfin qui garde les préférences d'affichage du compte (`DisplayPreferences`).
fn direct_host() -> (TestHost, Rc<RefCell<Value>>) {
    let host = TestHost::with_direct_session();
    let drawer = Rc::new(RefCell::new(
        json!({ "Id": "tentacle", "CustomPrefs": { "skipForwardLength": "30000" } }),
    ));
    let kept = drawer.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if path.starts_with("/DisplayPreferences/tentacle") {
            if request.method == HttpMethod::Post {
                *kept.borrow_mut() = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).unwrap();
                return Some(Ok(json_response(204, "")));
            }
            return Some(Ok(json_response(200, &kept.borrow().to_string())));
        }
        path.ends_with("/Views").then(|| Ok(json_response(200, VIEWS)))
    });
    (host, drawer)
}

#[test]
fn in_direct_mode_the_default_layout_is_what_the_core_serves_alone() {
    let (host, _) = direct_host();
    let reply = ask(&host, json!({ "type": "homeLayout" }));
    let layout = &reply["data"]["layout"];
    assert_eq!(layout["stored"], false, "{reply}");
    assert_eq!(layout["heroMode"], "reco");
    assert_eq!(layout["cardDensity"], "normal");
    assert_eq!(
        keys(&layout["catalog"]),
        ["resume", "nextUp", "watched", "watchlist", "favorites"]
    );
    // Jamais choisie : les bibliothèques s'ancrent avant « Déjà vu ».
    assert_eq!(
        keys(&reply["data"]["rows"]),
        [
            "resume",
            "nextUp",
            "library:films",
            "library:series",
            "watched",
            "watchlist",
            "favorites"
        ]
    );
    assert_eq!(
        reply["data"]["rows"][6],
        json!({ "key": "favorites", "enabled": false })
    );
}

#[test]
fn in_direct_mode_the_layout_is_kept_in_the_account_display_preferences() {
    let (host, drawer) = direct_host();
    let layout = json!({ "heroMode": "resume", "heroFixedItemId": null, "cardDensity": "large",
        "rows": [{ "key": "library:series", "enabled": true }, { "key": "resume", "enabled": false }, { "key": "library:partie", "enabled": true }] });
    let saved = ask(&host, json!({ "type": "homeLayoutSave", "layout": layout }));
    assert_eq!(saved["data"], true, "{saved}");
    // Rangé dans NOTRE clé ; ce que Jellyfin portait reste.
    assert_eq!(drawer.borrow()["CustomPrefs"]["skipForwardLength"], "30000");
    let stored: Value =
        serde_json::from_str(drawer.borrow()["CustomPrefs"]["tentacle.home-layout"].as_str().unwrap()).unwrap();
    assert_eq!(stored, layout);

    let reply = ask(&host, json!({ "type": "homeLayout" }));
    assert_eq!(reply["data"]["layout"]["stored"], true);
    assert_eq!(reply["data"]["layout"]["cardDensity"], "large");
    // Choisie : la bibliothèque disparue tombe, la nouvelle va au bout, le catalogue ajoute ses rangées éteintes.
    assert_eq!(
        keys(&reply["data"]["rows"]),
        [
            "library:series",
            "resume",
            "library:films",
            "nextUp",
            "watched",
            "watchlist",
            "favorites"
        ]
    );
}

#[test]
fn with_a_server_the_layout_is_its_route_and_its_catalog() {
    let host = TestHost::with_server_session();
    let served = json!({ "stored": true, "catalog": [{ "key": "resume", "enabled": true }, { "key": "reco:forYou", "enabled": true },
            { "key": "reco:forYouMovies", "enabled": false }, { "key": "watched", "enabled": true }],
        "layout": { "heroMode": "fixed", "heroFixedItemId": "it-1", "cardDensity": "compact",
            "rows": [{ "key": "reco:forYouMovies", "enabled": true }, { "key": "resume", "enabled": true }, { "key": "reco:legacy", "enabled": true }] } });
    host.http.json(
        HttpMethod::Get,
        "/api/preferences/home-layout",
        200,
        &served.to_string(),
    );
    host.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Views"),
        200,
        VIEWS,
    );
    host.http
        .json(HttpMethod::Put, "/api/preferences/home-layout", 200, r#"{"ok":true}"#);

    let reply = ask(&host, json!({ "type": "homeLayout" }));
    assert_eq!(reply["data"]["layout"]["heroFixedItemId"], "it-1", "{reply}");
    // Le serveur ne déclare pas `reco.moviesRow` : la rangée n'est pas offerte ; `reco:legacy` n'est plus servie.
    assert_eq!(
        keys(&reply["data"]["rows"]),
        ["resume", "library:films", "library:series", "reco:forYou", "watched"]
    );

    let layout = json!({ "heroMode": "random", "heroFixedItemId": null, "cardDensity": "normal", "rows": [{ "key": "resume", "enabled": true }] });
    assert_eq!(
        ask(&host, json!({ "type": "homeLayoutSave", "layout": layout }))["data"],
        true
    );
    let sent = host.http.last().unwrap();
    assert_eq!(
        (sent.method, sent.url.as_str()),
        (HttpMethod::Put, "https://tentacle.test/api/preferences/home-layout")
    );
    assert_eq!(
        serde_json::from_slice::<Value>(sent.body.as_deref().unwrap()).unwrap(),
        layout
    );
}

#[test]
fn an_invalid_layout_is_never_written() {
    let (host, drawer) = direct_host();
    for layout in [
        json!({ "heroMode": "autre", "cardDensity": "normal", "rows": [] }),
        json!({ "heroMode": "resume", "cardDensity": "énorme", "rows": [] }),
        json!({ "heroMode": "resume", "cardDensity": "normal", "rows": [{ "key": "library:../x", "enabled": true }] }),
        json!({ "heroMode": "resume", "cardDensity": "normal", "rows": [{ "key": "inconnue", "enabled": true }] }),
    ] {
        let refused = ask(&host, json!({ "type": "homeLayoutSave", "layout": layout }));
        assert_eq!(
            refused,
            json!({ "status": "refused", "code": "library_home_layout_invalid" })
        );
    }
    assert_eq!(drawer.borrow()["CustomPrefs"].get("tentacle.home-layout"), None);
}

#[test]
fn in_direct_mode_the_order_set_in_the_settings_is_the_one_of_the_home() {
    let (host, _) = direct_host();
    let accounts = |mut intent: Value| {
        intent["domain"] = json!("accounts");
        host.ask(intent)
    };
    // Les réglages offrent toutes les rangées, « Ma liste » comprise ; pas les bibliothèques seules.
    let shown = accounts(json!({ "type": "homeRowsEditor" }));
    let mut rows = shown["data"].as_array().cloned().expect("des rangées");
    assert_eq!(rows.len(), 7, "{shown}");
    // « Ma liste » monte entre les deux bibliothèques.
    let at = rows.iter().position(|row| row["key"] == "watchlist").expect("Ma liste");
    let mine = rows.remove(at);
    let series = rows.iter().position(|row| row["key"] == "library:series");
    rows.insert(series.expect("Séries"), mine);
    let visible: Vec<Value> = (rows.iter())
        .map(|row| json!({ "key": row["key"], "enabled": row["enabled"] }))
        .collect();
    let wanted = Value::Array(visible.clone());
    accounts(json!({ "type": "homeRowsSave", "visible": visible }));
    let home = ask(&host, json!({ "type": "homeLayout" }));
    assert_eq!(keys(&home["data"]["rows"]), keys(&wanted), "{home}");
    assert_eq!(home["data"]["layout"]["stored"], true);
}

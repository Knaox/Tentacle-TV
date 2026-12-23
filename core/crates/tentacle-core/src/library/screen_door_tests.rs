//! Les règles des écrans de la bibliothèque, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("library"), &kind));
    reply["data"].clone()
}

#[test]
fn the_billboard_turns_only_on_screen_and_in_front_of_someone() {
    assert_eq!(
        data(json!({ "domain": "library", "type": "billboardTimings" })),
        json!({ "rotateMs": 8000.0, "idleMs": 20000.0, "crossfadeMs": 1200.0, "entryFadeMs": 240.0 })
    );
    let activity = |on_screen: bool, idle: bool| {
        data(json!({ "domain": "library", "type": "billboardActivity",
            "placement": { "near": true, "onScreen": on_screen, "idle": idle, "dataSaver": false } }))
    };
    assert_eq!(activity(true, false), json!({ "haloMounted": true, "rotating": true }));
    assert_eq!(activity(true, true)["rotating"], json!(false));
    assert_eq!(activity(false, false)["rotating"], json!(false));
    let idle = |ms: f64| data(json!({ "domain": "library", "type": "billboardIdle", "sinceLastInputMs": ms }));
    assert_eq!((idle(19_999.0), idle(20_000.0)), (json!(false), json!(true)));
    let left = |now: f64| {
        data(json!({ "domain": "library", "type": "billboardRemaining",
            "rotateMs": 8000, "cycleStartedAt": 1000, "now": now }))
    };
    assert_eq!((left(4000.0), left(20_000.0)), (json!(5000.0), json!(0.0)));
}

#[test]
fn a_whole_list_is_highlighted_at_once_in_javascript_indexes() {
    let texts = json!(["Spider-Man", "Batman", "🎬 Pokémon : le film"]);
    let ranges = data(json!({ "domain": "library", "type": "searchHighlights", "texts": texts, "query": "man poke" }));
    // L'emoji compte pour DEUX unités : `"🎬 Pokémon".slice(3, 7)` vaut « Poké ».
    assert_eq!(ranges, json!([[[7, 10]], [], [[3, 7]]]));
    let of_terms =
        data(json!({ "domain": "library", "type": "searchHighlights", "texts": texts, "terms": ["spider"] }));
    assert_eq!(of_terms, json!([[[0, 6]], [], []]));
}

#[test]
fn people_say_their_roles_then_their_titles() {
    let people = json!([{ "roles": ["Actor", "Director", "Writer"], "count": 12 }, { "roles": [], "count": 3 }]);
    let meta = data(json!({ "domain": "library", "type": "searchPeopleMeta", "people": people }));
    assert_eq!(meta[0]["parts"].as_array().map(Vec::len), Some(2));
    assert_eq!(meta[0]["parts"][0]["key"], "search:role_Actor");
    assert_eq!(meta[0]["tail"]["params"][0], json!({ "name": "count", "value": "12" }));
    assert_eq!(meta[1]["parts"][0]["key"], "search:titles");
    assert_eq!(meta[1]["tail"], Value::Null);
}

#[test]
fn a_card_orders_its_states_and_an_outage_names_who_is_missing() {
    assert_eq!(
        data(json!({ "domain": "library", "type": "cardStatusOrder" })),
        json!(["watchlist", "favorite", "watched"])
    );
    let words = |direct: bool| {
        data(json!({ "domain": "library", "type": "connectivityWords", "kind": "server", "direct": direct }))
    };
    assert_eq!(words(true)["copy"]["titleKey"], "errors:connectivityJellyfinTitle");
    assert_eq!(words(false)["copy"]["titleKey"], "errors:connectivityServerTitle");
    assert_eq!(words(false)["offlineModeKey"], "errors:connectivityOfflineMode");
}

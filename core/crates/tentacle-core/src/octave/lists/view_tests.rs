//! La VUE d'une liste par la porte (`octave.listView`) : les règles une à une,
//! puis la parité avec `listView.ts` sur les cas communs.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::parity;

fn view(host: &TestHost, ask: Value) -> Value {
    let mut intent = ask;
    intent["domain"] = json!("octave");
    intent["type"] = json!("listView");
    host.ask(intent)["data"].clone()
}

fn row(key: &str, title: &str, artists: &[&str], library: bool, plays: Option<f64>) -> Value {
    let stats = plays.map(|plays| json!({ "addedAt": null, "plays": plays, "lastPlayedAt": null }));
    json!({ "key": key, "title": title, "artist": artists.first().copied().unwrap_or(""), "album": "", "disc": null,
        "track": null, "durationMs": null, "year": null, "recording": null, "stats": stats, "artists": artists, "library": library })
}

#[test]
fn a_search_finds_a_word_without_its_accents_in_any_artist_and_blocks_the_drag() {
    let host = TestHost::new();
    let rows = json!([
        row("a", "Halo", &["Jay", "Beyoncé"], true, None),
        row("b", "Aube", &["Zaz"], true, None),
    ]);
    let prefs = json!({ "sort": "custom", "direction": "asc", "custom": null });
    let told = view(&host, json!({ "rows": rows, "prefs": prefs, "query": "  BEYONCE " }));
    assert_eq!(
        told["order"],
        json!([0]),
        "le second artiste compte, sans accents ni casse"
    );
    assert_eq!(told["block"], "search");
    let told = view(&host, json!({ "rows": rows, "prefs": prefs, "query": "?!" }));
    assert_eq!(told["order"], json!([0, 1]), "de la ponctuation seule ne cherche rien");
    assert_eq!(told["block"], Value::Null);
}

#[test]
fn only_the_filters_that_mean_something_are_offered_and_an_other_one_falls_back_to_all() {
    let host = TestHost::new();
    let prefs = json!({ "sort": "custom", "direction": "asc", "custom": null });
    let mixed = json!([
        row("a", "A", &[], true, Some(0.0)),
        row("b", "B", &[], false, Some(2.0))
    ]);
    let told = view(&host, json!({ "rows": mixed, "prefs": prefs, "filter": "elsewhere" }));
    assert_eq!(told["filters"], json!(["all", "library", "elsewhere", "unplayed"]));
    assert_eq!(
        (told["order"].clone(), told["block"].clone()),
        (json!([1]), json!("filter"))
    );

    let library_only = json!([row("a", "A", &[], true, None), row("b", "B", &[], true, None)]);
    let told = view(
        &host,
        json!({ "rows": library_only, "prefs": prefs, "filter": "elsewhere" }),
    );
    assert_eq!(told["filters"], json!(["all"]));
    assert_eq!(
        (told["filter"].clone(), told["order"].clone()),
        (json!("all"), json!([0, 1]))
    );
    // Sans statistiques, les tris d'écoute ne montreraient rien.
    assert_eq!(
        told["sorts"],
        json!(["custom", "title", "artist", "album", "duration", "year"])
    );
}

#[derive(Deserialize)]
struct ViewCase {
    collation: Vec<(String, u32)>,
    #[serde(flatten)]
    ask: Value,
}

#[test]
fn the_view_matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<ViewCase, Value>("octave/list-view.cases.json");
    assert!(cases.len() >= 80, "trop peu de cas : {}", cases.len());
    for case in cases {
        let host = TestHost::new();
        let ranks: HashMap<String, u32> = case.input.collation.into_iter().collect();
        host.platform
            .collate_with(move |keys, _| keys.iter().map(|key| ranks[key]).collect());
        let told = view(&host, case.input.ask);
        parity::assert_same_json(&told, &case.expected, &case.name);
    }
}

#[test]
fn a_drag_moves_a_row_among_all_and_keeps_the_identity_of_a_pending_track() {
    let host = TestHost::new();
    let row = |row_key: &str, key: &str, pending: bool, entry: Option<&str>| json!({ "rowKey": row_key, "key": key, "title": "Aube", "artist": "Zaz", "recording": null, "pending": pending, "entryId": entry });
    // « Sur cet appareil » : deux titres montrés parmi trois ; le second glissé en tête.
    let (a, b, c) = (
        row("a", "jf:a", false, Some("ea")),
        row("b", "jf:b", false, None),
        row("c", "x:c", true, None),
    );
    let ask = json!({ "domain": "octave", "type": "listMove", "shown": [a, c], "full": [a, b, c], "natural": [a, b, c],
        "from": 1, "to": 0, "prefs": { "sort": "title", "direction": "desc", "custom": null } });
    let told = host.ask(ask)["data"].clone();
    assert_eq!(told["prefs"]["sort"], "custom");
    assert_eq!(told["prefs"]["direction"], "desc", "le sens est gardé");
    assert_eq!(
        told["prefs"]["custom"],
        json!([{ "k": "x:c", "r": "s:aube|zaz" }, { "k": "jf:a" }, { "k": "jf:b" }]),
        "l'attente garde son identité ; le titre caché garde sa place"
    );
    assert_eq!(told["base"], json!(["jf:a", "jf:b", "x:c"]));
    assert_eq!(
        told["jellyfin"],
        json!({ "entryIds": ["ea"], "keys": ["jf:a"], "base": ["jf:a"] })
    );
}

#[derive(Deserialize)]
struct MoveCase {
    #[serde(flatten)]
    ask: Value,
}

#[test]
fn the_drag_matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<MoveCase, Value>("octave/list-move.cases.json");
    assert!(cases.len() >= 50, "trop peu de cas : {}", cases.len());
    for case in cases {
        let host = TestHost::new();
        let mut intent = case.input.ask;
        intent["domain"] = json!("octave");
        intent["type"] = json!("listMove");
        parity::assert_same_json(&host.ask(intent)["data"], &case.expected, &case.name);
    }
}

//! L'historique de la recherche et les écoutes qui en naissent, notés par le moteur.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ask, keys};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::player::rig::{Rig, id, track as rig_track};
use crate::octave::rows::tests::octave;

#[test]
fn the_account_keeps_the_history_and_receives_once_what_the_device_had() {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.searchHistory"]);
    host.platform
        .set_item("tentacle_octave_recent_searches", r#"["daft punk"]"#);
    let account = Rc::new(RefCell::new(
        json!({ "queries": [{ "text": "justice", "at": 5 }], "tracks": [] }),
    ));
    let server = account.clone();
    host.http.handle(move |request| {
        let url = path_and_query(&request.url);
        if !url.starts_with("/api/music/search-history") {
            return None;
        }
        let mut kept = server.borrow_mut();
        if request.method == HttpMethod::Post && !url.ends_with("/forget") {
            let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
            let mut queries = body["queries"].as_array().cloned().unwrap_or_default();
            queries.extend(kept["queries"].as_array().unwrap().iter().cloned());
            kept["queries"] = Value::Array(queries);
        } else if url.ends_with("/forget") {
            *kept = json!({ "queries": [], "tracks": [] });
        }
        Some(Ok(json_response(200, &kept.to_string())))
    });
    let home = |arrival: u32| ask(&host, json!({ "type": "searchHome", "arrival": arrival }));
    // Ce que l'appareil sait, tout de suite ; le compte ensuite.
    assert_eq!(home(1)["recents"], json!(["daft punk"]));
    host.settle();
    assert_eq!(home(1)["recents"], json!(["daft punk", "justice"]));
    assert_eq!(
        host.platform.item("tentacle_octave_search_history_synced").as_deref(),
        Some("true")
    );
    host.settle();
    let posts = host.http.count(HttpMethod::Post, "/api/music/search-history");
    home(2);
    host.settle();
    assert_eq!(
        host.http.count(HttpMethod::Post, "/api/music/search-history"),
        posts,
        "versé une seule fois"
    );
    // Un geste se voit avant la réponse, et l'appareil en garde le miroir.
    ask(&host, json!({ "type": "searchRemember", "text": "  Air  France " }));
    assert_eq!(home(2)["recents"][0], "Air France");
    host.settle();
    assert!(
        host.platform
            .item("tentacle_octave_recent_searches")
            .unwrap()
            .starts_with(r#"["Air France""#)
    );
    ask(&host, json!({ "type": "searchForget", "what": { "kind": "all" } }));
    let empty = home(2);
    assert_eq!(
        (&empty["recents"], &empty["inAccount"], &empty["empty"]),
        (&json!([]), &json!(true), &json!(true))
    );
}

#[test]
fn a_title_chosen_in_the_results_is_noted_and_its_first_sound_too() {
    let rig = Rig::new(3);
    rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": "app" }));
    let play = |index: usize, context: &str| {
        rig.act(
            json!({ "do": "playList", "tracks": [rig_track(0), rig_track(1)], "index": index, "contextId": context }),
        );
        rig.host.settle();
    };
    ask(&rig.host, json!({ "type": "searchRemember", "text": "nuit" }));
    play(0, "search:nuit:side");
    let home = |arrival: u32| ask(&rig.host, json!({ "type": "searchHome", "arrival": arrival }));
    let first = home(1);
    assert_eq!(keys(&first["tracks"]), [format!("jf:{}", id(0))]);
    assert_eq!(first["cards"], json!([]), "aucun son n'est encore sorti");
    rig.engine_state("playing", &format!("jf:{}", id(0)), 1_000);
    rig.host.settle();
    assert_eq!(home(1)["cards"], json!([]), "rien n'apparaît sous les yeux");
    let card = &home(2)["cards"][0];
    assert_eq!(
        (&card["query"], keys(&card["tracks"])),
        (&json!("nuit"), vec![format!("jf:{}", id(0))])
    );
    // Un titre lancé d'un album n'est pas un titre cherché.
    play(1, "album:a");
    assert_eq!(home(3)["tracks"].as_array().unwrap().len(), 1);
    // La recherche oubliée emporte le lien de ses écoutes.
    ask(
        &rig.host,
        json!({ "type": "searchForget", "what": { "kind": "query", "text": "NUIT" } }),
    );
    assert_eq!((&home(4)["recents"], &home(4)["cards"]), (&json!([]), &json!([])));
}

//! Les extras d'une fiche, PAR LA PORTE : le plan à parité avec le
//! TypeScript, et la lecture des extras locaux chez Jellyfin.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::extras::local_extras_to_fetch;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::parity;

#[test]
fn the_extras_plan_matches_the_typescript_rule() {
    let cases = parity::load::<Value, Value>("library/fiche-extras-plan.cases.json");
    assert!(cases.len() >= 10, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let reply = host.ask(json!({ "domain": "library", "type": "ficheExtrasPlan", "input": case.input }));
        assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
        parity::assert_same_json(&reply["data"], &case.expected, &case.name);
    }
}

#[test]
fn which_local_lists_to_ask_for_matches_the_typescript_rule() {
    for case in parity::load::<Value, Value>("library/local-extras-to-fetch.cases.json") {
        let (trailers, features) = local_extras_to_fetch(Some(&case.input));
        parity::assert_same_json(
            &json!({ "trailers": trailers, "features": features }),
            &case.expected,
            &case.name,
        );
    }
}

#[test]
fn local_extras_are_read_trailers_first_without_duplicates_and_skip_empty_counts() {
    let host = TestHost::with_direct_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        sink.borrow_mut().push(path.clone());
        let body = if path.ends_with("/s1/LocalTrailers") {
            json!([{ "Id": "t1" }])
        } else if path.ends_with("/s1/SpecialFeatures") {
            json!([{ "Id": "f1" }, { "Id": "t1" }])
        } else {
            json!([{ "Id": "f2" }])
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let owners = json!([{ "Id": "s1" }, { "Id": "x2", "LocalTrailerCount": 0, "SpecialFeatureCount": 1 }]);
    let reply = host.ask(json!({ "domain": "library", "type": "localExtras", "owners": owners }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let ids: Vec<&str> = reply["data"]["local"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["Id"].as_str())
        .collect();
    assert_eq!(ids, vec!["t1", "f1", "f2"]);
    assert_eq!(reply["data"]["ownerOf"]["f2"], "x2");
    assert_eq!(reply["data"]["trailerIds"], json!(["t1"]));
    assert!(
        !seen.borrow().iter().any(|path| path.contains("/x2/LocalTrailers")),
        "un compteur à 0 ne demande rien"
    );
}

//! Les langues par bibliothèque, PAR LA PORTE : la liste lue chez le serveur, une préférence
//! posée puis retirée (chaque geste rend la liste relue) ; sans serveur, refusé.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

#[test]
fn a_library_preference_is_read_set_and_reset_through_the_server() {
    let host = TestHost::with_server_session();
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        log.borrow_mut().push(format!("{:?} {path}", request.method));
        let body = match (request.method, path.as_str()) {
            (HttpMethod::Get, "/api/preferences/") => json!([
                { "libraryId": "films", "audioLang": "fre", "subtitleLang": null, "subtitleMode": "none" },
                { "bogus": true }
            ]),
            (HttpMethod::Put, "/api/preferences") => {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
                log.borrow_mut().push(format!("corps {body}"));
                json!({ "ok": true })
            }
            (HttpMethod::Delete, "/api/preferences/series") => json!({ "ok": true }),
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let read = host.ask(json!({ "domain": "accounts", "type": "libraryPrefs" }));
    assert_eq!(
        read["data"]["preferences"],
        json!([{ "libraryId": "films", "audioLang": "fre", "subtitleLang": null, "subtitleMode": "none" }]),
        "{read}"
    );
    let set = host.ask(
        json!({ "domain": "accounts", "type": "libraryPrefSet", "libraryId": "series",
        "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always" }),
    );
    assert!(set["data"]["preferences"].is_array(), "{set}");
    let reset = host.ask(json!({ "domain": "accounts", "type": "libraryPrefReset", "libraryId": "series" }));
    assert!(reset["data"]["preferences"].is_array(), "{reset}");
    let asked = seen.borrow().join(" | ");
    // La route du serveur : `PUT /api/preferences`, la bibliothèque dans le corps.
    assert!(asked.contains("Put /api/preferences |"), "{asked}");
    assert!(asked.contains(r#""libraryId":"series""#), "{asked}");
    assert!(asked.contains(r#""subtitleMode":"always""#), "{asked}");
    assert!(asked.contains("Delete /api/preferences/series"), "{asked}");
}

#[test]
fn without_a_server_the_library_preferences_are_refused() {
    let host = TestHost::with_direct_session();
    let read: Value = host.ask(json!({ "domain": "accounts", "type": "libraryPrefs" }));
    assert_eq!(read["status"], "refused", "{read}");
}

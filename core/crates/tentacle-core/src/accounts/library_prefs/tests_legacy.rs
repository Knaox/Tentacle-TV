//! La mise à jour depuis la 1.40.1, par la porte : les langues que l'ancienne app avait rangées dans sa base.
use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::offline::runtime::testing::use_memory_files;

fn ask(host: &TestHost, domain: &str, mut intent: Value) -> Value {
    intent["domain"] = json!(domain);
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

/// Un serveur qui note ce qu'on lui envoie, et la base des titres gardés de l'app d'avant.
fn updated(settings: &[(&str, Value)]) -> (TestHost, Rc<RefCell<Vec<String>>>) {
    let host = TestHost::with_server_session();
    let sent: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = sent.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body = match request.method {
            HttpMethod::Get if path.starts_with("/api/preferences") => json!([]),
            HttpMethod::Put | HttpMethod::Delete => {
                let body = String::from_utf8_lossy(request.body.as_deref().unwrap_or_default()).into_owned();
                log.borrow_mut().push(format!("{:?} {path} {body}", request.method));
                json!({ "ok": true })
            }
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    use_memory_files(&host.context());
    ask(
        &host,
        "offline",
        json!({ "type": "engineOpen", "dbPath": ":memory:", "mediaRoot": "/media" }),
    );
    for (name, value) in settings {
        let key = format!("{name}{TEST_USER_ID}");
        ask(
            &host,
            "offline",
            json!({ "type": "settingSet", "key": key, "value": value.to_string() }),
        );
    }
    (host, sent)
}

fn setting(host: &TestHost, name: &str) -> Value {
    ask(
        host,
        "offline",
        json!({ "type": "settingGet", "key": format!("{name}{TEST_USER_ID}") }),
    )
}

#[test]
fn a_choice_made_offline_before_the_update_still_reaches_the_server_once() {
    let (host, sent) = updated(&[(
        "tentacle_pending_prefs_",
        json!([
            { "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "signs" },
            { "libraryId": "films", "audioLang": null, "subtitleLang": null, "subtitleMode": "none", "reset": true },
            "illisible"
        ]),
    )]);
    let report = ask(&host, "accounts", json!({ "type": "libraryPrefsSync" }));
    assert_eq!(report["remaining"], 0, "{report}");
    let first = sent.borrow().join(" | ");
    assert!(
        first.contains(r#""libraryId":"animes""#) && first.contains(r#""subtitleMode":"signs""#),
        "{first}"
    );
    assert_eq!(setting(&host, "tentacle_pending_prefs_"), json!("[]"));
    // Une fois, pas deux.
    let count = sent.borrow().len();
    ask(&host, "accounts", json!({ "type": "libraryPrefsSync" }));
    assert_eq!(sent.borrow().len(), count);
}

#[test]
fn a_kept_title_speaks_its_language_at_the_first_opening_even_without_a_network() {
    let (host, sent) = updated(&[
        (
            "tentacle_library_prefs_",
            json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always" }]),
        ),
        ("tentacle_libraries_", json!([{ "id": "animes", "name": "Animés" }])),
        (
            "tentacle_item_tracks_",
            json!([{ "itemId": "e1", "audioLang": "eng", "subtitleLang": null, "subtitleMode": "none", "seq": 4 }]),
        ),
    ]);
    host.ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    let track = |lang: &str| json!({ "id": lang, "lang": lang });
    let tracks = |item: &str| {
        json!({ "type": "localTracks", "itemId": item, "libraryId": "animes",
            "audio": [track("jpn"), track("eng")], "subtitles": [], "sideCars": [] })
    };
    let of_its_library = ask(&host, "accounts", tracks("e9"));
    let of_its_own = ask(&host, "accounts", tracks("e1"));
    assert_ne!(
        of_its_library, of_its_own,
        "le choix d'un titre passe devant celui de sa bibliothèque"
    );
    let page = ask(&host, "accounts", json!({ "type": "libraryPrefs" }));
    assert_eq!(
        page["libraries"],
        json!([{ "id": "animes", "name": "Animés" }]),
        "{page}"
    );
    assert_eq!(page["preferences"][0]["subtitleLang"], "fre", "{page}");
    assert!(sent.borrow().is_empty());
}

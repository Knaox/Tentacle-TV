//! « Ne plus me proposer », PAR LA PORTE : en direct, le titre écarté part dans
//! les préférences du compte chez Jellyfin et la page suivante ne le propose
//! plus ; avec un serveur, le geste lui est confié tel qu'aujourd'hui.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::reco_dismiss::{DISMISSED_MAX, read_dismissed, with_dismissed};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const RECORDED: &[&str] = &[
    "discovery_loved",
    "discovery_watched",
    "discovery_series",
    "discovery_similar_1",
    "discovery_similar_2",
    "discovery_similar_3",
    "discovery_similar_4",
    "discovery_similar_5",
    "discovery_similar_6",
    "discovery_best_unplayed",
];

/// Un Jellyfin enregistré, plus un rangement de préférences tenu en mémoire
/// (ce que Jellyfin garde sous `/DisplayPreferences/tentacle`).
fn direct_host_with_prefs() -> (TestHost, Rc<RefCell<Value>>) {
    let host = TestHost::with_direct_session();
    let drawer = Rc::new(RefCell::new(json!({ "Id": "tentacle", "CustomPrefs": {} })));
    let kept = drawer.clone();
    host.http.handle(move |request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle") {
            return None;
        }
        if request.method == HttpMethod::Post {
            let body = request
                .body
                .as_deref()
                .and_then(|bytes| serde_json::from_slice(bytes).ok());
            *kept.borrow_mut() = body.unwrap_or(Value::Null);
            return Some(Ok(json_response(204, "")));
        }
        Some(Ok(json_response(200, &kept.borrow().to_string())))
    });
    for file in RECORDED {
        host.http.replay(&format!("jellyfin/{file}.json"));
    }
    (host, drawer)
}

fn for_you_keys(host: &TestHost) -> Vec<String> {
    let reply = host.ask(json!({ "domain": "discovery", "type": "recoPage" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"]["page"]["rows"][0]["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item["key"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn dismiss(host: &TestHost, key: &str) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "recoFeedback", "itemKey": key, "action": "dismissed" }))
}

#[test]
fn in_direct_a_dismissed_title_is_kept_in_the_account_preferences_and_no_longer_proposed() {
    let (host, drawer) = direct_host_with_prefs();
    let before = for_you_keys(&host);
    assert_eq!(before[0], "movie:9761", "le premier du mélange (Elephants Dream)");

    let reply = dismiss(&host, "movie:9761");
    assert_eq!(reply["status"], "ok", "{reply}");
    // Gardé chez Jellyfin, sous la clé du document, en TEXTE JSON (Jellyfin ne garde que des textes).
    let stored = drawer.borrow()["CustomPrefs"]["tentacle.reco-dismissed"].clone();
    let stored: Value = serde_json::from_str(stored.as_str().unwrap_or("null")).unwrap_or(Value::Null);
    assert_eq!(stored, json!({ "keys": ["movie:9761"] }));

    let after = for_you_keys(&host);
    assert!(!after.contains(&"movie:9761".to_owned()), "{after:?}");
    // Écarté APRÈS le calcul : l'ordre des autres ne change pas, la place laissée revient au suivant.
    let rest: Vec<&String> = before.iter().filter(|key| *key != "movie:9761").collect();
    assert_eq!(after.iter().take(rest.len()).collect::<Vec<_>>(), rest);
}

#[test]
fn in_direct_dismissing_twice_keeps_one_entry_and_the_page_survives_unreadable_preferences() {
    let (host, drawer) = direct_host_with_prefs();
    assert_eq!(dismiss(&host, "movie:9761")["status"], "ok");
    assert_eq!(dismiss(&host, "movie:9761")["status"], "ok");
    let stored = drawer.borrow()["CustomPrefs"]["tentacle.reco-dismissed"].clone();
    assert_eq!(stored, json!(r#"{"keys":["movie:9761"]}"#));
    // Un rangement illisible ne coûte pas la page : rien d'écarté.
    *drawer.borrow_mut() = json!({ "CustomPrefs": { "tentacle.reco-dismissed": "pas du JSON" } });
    assert_eq!(for_you_keys(&host)[0], "movie:9761");
}

#[test]
fn with_a_server_the_gesture_goes_to_its_feedback_route() {
    let host = TestHost::with_server_session();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if request.method != HttpMethod::Post || path != "/api/reco/feedback" {
            return None;
        }
        let body: Value = request
            .body
            .as_deref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or(Value::Null);
        sink.borrow_mut().push(body);
        Some(Ok(json_response(200, r#"{"id":"f1"}"#)))
    });
    let reply = host.ask(
        json!({ "domain": "discovery", "type": "recoFeedback", "itemKey": "tv:1399", "action": "not_interested" }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(
        *seen.borrow(),
        vec![json!({ "itemKey": "tv:1399", "action": "not_interested" })]
    );
}

#[test]
fn an_empty_key_is_refused() {
    let (host, _) = direct_host_with_prefs();
    let reply = dismiss(&host, "  ");
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "invalid_intent");
}

#[test]
fn the_document_has_no_duplicates_keeps_the_latest_last_and_is_bounded() {
    let keys: Vec<String> = (0..DISMISSED_MAX).map(|n| format!("movie:{n}")).collect();
    let next = with_dismissed(&keys, "movie:0");
    let read = read_dismissed(Some(&next));
    assert_eq!(read.len(), DISMISSED_MAX);
    assert_eq!(read.last().map(String::as_str), Some("movie:0"));
    let next = with_dismissed(&read, "tv:7");
    let read = read_dismissed(Some(&next));
    assert_eq!(read.len(), DISMISSED_MAX);
    assert_eq!(read[0], "movie:2", "le plus ancien s'en va");
    assert_eq!(read.last().map(String::as_str), Some("tv:7"));
    assert!(read_dismissed(Some(&json!({ "keys": "x" }))).is_empty());
    assert!(read_dismissed(None).is_empty());
}

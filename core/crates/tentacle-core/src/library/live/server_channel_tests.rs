//! Le canal du serveur Tentacle, sur des sockets et une horloge de doublure.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::server_channel;
use crate::host::testing::{TEST_TOKEN, TEST_USER_ID, TestHost};

fn ask(host: &TestHost, kind: &str) -> Value {
    host.ask(json!({ "domain": "library", "type": kind }))
}

fn listen(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "library" {
            sink.borrow_mut().push(event);
        }
    });
    heard
}

/// Un serveur Tentacle qui accepte le jeton.
fn started() -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    let heard = listen(&host);
    let status = ask(&host, "liveStart");
    assert_eq!(status["data"]["running"], true, "{status}");
    assert_eq!(status["data"]["provider"], "tentacle");
    host.settle();
    (host, heard)
}

fn sent(host: &TestHost) -> Vec<Value> {
    host.sockets
        .last()
        .unwrap()
        .sent_texts()
        .iter()
        .map(|text| serde_json::from_str(text).unwrap())
        .collect()
}

#[test]
fn the_channel_authenticates_by_its_first_message_then_announces_itself() {
    let (host, _) = started();
    let attempts = host.sockets.attempts();
    assert_eq!(attempts.len(), 1);
    // Le jeton n'est ni dans l'adresse ni dans un en-tête : il part dans le premier message.
    assert_eq!(attempts[0].url, "wss://tentacle.test/api/ws");
    assert!(attempts[0].headers.is_empty());
    let messages = sent(&host);
    assert_eq!(messages[0], json!({ "type": "auth", "token": TEST_TOKEN }));
    assert_eq!(messages[1]["type"], "session:hello");
    assert_eq!(messages[1]["version"], 1);
    assert!(messages[1]["deviceId"].is_string() && messages[1]["client"].is_string());
    // Un battement toutes les 30 s.
    host.advance(30_000);
    assert_eq!(sent(&host)[2]["type"], "ping");
    assert!(sent(&host)[2]["t"].is_number());
}

#[test]
fn the_server_says_which_rows_to_refresh_and_how_jellyfin_is() {
    let (host, heard) = started();
    let server = host.sockets.last().unwrap();
    server.server_sends(r#"{"type":"home:update","carousel":"recently_added","action":"refresh"}"#);
    server.server_sends(r#"{"type":"home:update","carousel":"watchlist","action":"refresh"}"#);
    server.server_sends(r#"{"type":"server:jellyfin","state":"restarting","since":1794000000000}"#);
    server.server_sends(r#"{"type":"server:jellyfin","state":"restarting","since":1794000000000}"#);
    server.server_sends(r#"{"type":"pong","t":1,"serverTime":2}"#);
    host.settle();
    let events = heard.borrow().clone();
    assert_eq!(events.len(), 3, "{events:?}");
    // Les MÊMES évènements qu'en direct.
    assert_eq!(
        events[0],
        json!({ "domain": "library", "type": "homeUpdate", "userId": TEST_USER_ID, "carousels": ["recently_added"],
            "queryKeys": [["latest-items"], ["libraries"]] })
    );
    assert_eq!(
        events[1]["queryKeys"],
        json!([["watchlist"], ["watchlist-series-ids"], ["watchlist-pending"]])
    );
    assert_eq!(events[2]["type"], "jellyfinHealth");
    assert_eq!(events[2]["health"]["state"], "restarting");
    let view = ask(&host, "liveHealth");
    assert_eq!(view["data"]["view"]["phase"], "outage");
    server.server_sends(r#"{"type":"server:jellyfin","state":"up","since":1794000005000}"#);
    host.settle();
    assert_eq!(ask(&host, "liveHealth")["data"]["health"]["recoveries"], 1);
}

#[test]
fn a_fresh_notification_refreshes_the_bell_and_the_tickets() {
    let (host, heard) = started();
    let server = host.sockets.last().unwrap();
    server.server_sends(r#"{"type":"notifications:update","action":"refresh"}"#);
    host.settle();
    let events = heard.borrow().clone();
    assert_eq!(
        events,
        vec![
            json!({ "domain": "library", "type": "homeUpdate", "userId": TEST_USER_ID,
            "carousels": ["notifications"], "queryKeys": [["notifications"], ["tickets"], ["ticket"]] })
        ]
    );
}

#[test]
fn another_domain_reads_and_writes_on_the_same_channel() {
    let (host, _) = started();
    let context = host.context();
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let sink = seen.clone();
    server_channel::subscribe(&context, move |message| {
        sink.borrow_mut()
            .push(message["type"].as_str().unwrap_or("?").to_owned());
    });
    host.sockets
        .last()
        .unwrap()
        .server_sends(r#"{"type":"wt:state","room":"r1"}"#);
    host.settle();
    assert_eq!(*seen.borrow(), ["wt:state"]);
    assert!(server_channel::send(&context, &json!({ "type": "wt:ping" })));
    assert_eq!(sent(&host).last().unwrap()["type"], "wt:ping");
}

#[test]
fn a_lost_channel_is_reopened_and_a_refused_token_is_not() {
    let (host, _) = started();
    host.sockets.last().unwrap().server_closes(1006);
    host.advance(1_000);
    assert_eq!(host.sockets.attempts().len(), 2, "rouvert une seconde après");
    assert_eq!(sent(&host)[0]["type"], "auth");

    // Le serveur n'a pas pu vérifier le jeton : le canal reste, on réessaiera.
    host.sockets
        .last()
        .unwrap()
        .server_sends(r#"{"type":"auth_error","reason":"server_unreachable"}"#);
    host.settle();
    assert!(host.sockets.last().unwrap().closed().is_none());
    // Jeton refusé : fermé pour de bon.
    host.sockets
        .last()
        .unwrap()
        .server_sends(r#"{"type":"auth_error","reason":"invalid_token"}"#);
    host.settle();
    assert!(host.sockets.last().unwrap().closed().is_some());
    host.advance(120_000);
    assert_eq!(host.sockets.attempts().len(), 2);
    assert_eq!(
        ask(&host, "liveStart")["data"]["running"],
        true,
        "un nouveau départ rouvre le canal"
    );
    host.settle();
    assert_eq!(host.sockets.attempts().len(), 3);

    assert_eq!(ask(&host, "liveStop")["data"]["provider"], Value::Null);
    host.settle();
    assert!(host.sockets.last().unwrap().closed().is_some());
    assert!(!server_channel::send(&host.context(), &json!({ "type": "ping" })));
}

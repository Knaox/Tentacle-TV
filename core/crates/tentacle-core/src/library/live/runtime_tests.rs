//! La veille EN DIRECT, sur des sockets et une horloge de doublure : ce que la
//! socket du compte fait dire au cœur, et comment il la tient.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

fn ask(host: &TestHost, kind: &str) -> Value {
    host.ask(json!({ "domain": "library", "type": kind }))
}

/// Les évènements `library` que le cœur dit, dans l'ordre.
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

fn message(kind: &str, data: Value) -> String {
    json!({ "MessageType": kind, "Data": data }).to_string()
}

/// Un Jellyfin joignable : il rend son `Id`, et l'appel authentifié répond.
fn jellyfin_is_up(host: &TestHost) {
    host.http.json(
        HttpMethod::Get,
        "/System/Info/Public",
        200,
        r#"{"Id":"abc","Version":"10.11.11"}"#,
    );
    host.http.json(HttpMethod::Get, "/System/Info", 403, "{}");
}

fn started() -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_direct_session();
    jellyfin_is_up(&host);
    let heard = listen(&host);
    let status = ask(&host, "liveStart");
    assert_eq!(status["data"]["running"], true, "{status}");
    host.settle();
    (host, heard)
}

#[test]
fn the_account_socket_is_opened_with_the_account_token_in_a_header() {
    let (host, _) = started();
    let attempts = host.sockets.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].url, "wss://jellyfin.test/socket");
    assert!(
        attempts[0]
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.contains("Token="))
    );
    // Démarrer deux fois ne l'ouvre pas deux fois.
    ask(&host, "liveStart");
    host.settle();
    assert_eq!(host.sockets.attempts().len(), 1);
}

#[test]
fn library_and_user_data_events_tell_which_rows_to_refresh() {
    let (host, heard) = started();
    let server = host.sockets.last().unwrap();
    server.server_sends(&message("LibraryChanged", json!({ "ItemsAdded": ["a"] })));
    server.server_sends(&message("LibraryChanged", json!({ "ItemsAdded": ["b"] })));
    server.server_sends(&message(
        "UserDataChanged",
        json!({ "UserId": TEST_USER_ID, "UserDataList": [] }),
    ));
    server.server_sends(&message("Sessions", json!([])));
    server.server_sends("pas du JSON");
    host.settle();
    assert_eq!(
        *heard.borrow(),
        [
            json!({ "domain": "library", "type": "homeUpdate", "userId": null, "carousels": ["recently_added"],
                "queryKeys": [["latest-items"], ["libraries"]] }),
            json!({ "domain": "library", "type": "homeUpdate", "userId": TEST_USER_ID,
                "carousels": ["watched", "watchlist", "favorites", "continue_watching"],
                "queryKeys": [["watched-items"], ["watchlist"], ["watchlist-series-ids"], ["watchlist-pending"],
                    ["favorites"], ["favorite-series-ids"], ["resume-items"], ["next-up"]] }),
        ]
    );
    // Deux secondes plus tard, le même évènement compte de nouveau.
    host.advance(2_000);
    server.server_sends(&message("LibraryChanged", json!({})));
    host.settle();
    assert_eq!(heard.borrow().len(), 3);
}

#[test]
fn the_socket_is_kept_alive_and_reopened_after_a_long_silence() {
    let (host, _) = started();
    let server = host.sockets.last().unwrap();
    server.server_sends(&message("ForceKeepAlive", json!(60)));
    host.settle();
    assert_eq!(server.sent_texts(), [r#"{"MessageType":"KeepAlive"}"#]);
    host.advance(30_000);
    assert_eq!(server.sent_texts().len(), 2, "un KeepAlive toutes les 30 s");
    // 95 s sans rien recevoir : la socket est refermée, puis rouverte une seconde après.
    host.advance(90_000);
    assert!(server.closed().is_some());
    host.advance(1_000);
    assert_eq!(host.sockets.attempts().len(), 2);
    // Jellyfin répond à la sonde : aucune panne n'est dite.
    assert_eq!(ask(&host, "liveHealth")["data"]["health"]["state"], "up");
}

#[test]
fn an_announced_restart_is_told_then_probed_until_jellyfin_gives_its_id() {
    let (host, heard) = started();
    let server = host.sockets.last().unwrap();
    server.server_sends(&message("ServerRestarting", Value::Null));
    host.settle();
    let states = |heard: &Rc<RefCell<Vec<Value>>>| -> Vec<String> {
        heard
            .borrow()
            .iter()
            .filter(|event| event["type"] == "jellyfinHealth")
            .filter_map(|event| event["health"]["state"].as_str().map(str::to_owned))
            .collect()
    };
    assert_eq!(states(&heard), ["restarting"]);
    let view = ask(&host, "liveHealth");
    assert_eq!(view["data"]["view"]["phase"], "outage");
    assert_eq!(view["data"]["view"]["suppressErrors"], true);

    // Jellyfin s'en va : la socket tombe, la sonde échoue ; un redémarrage annoncé a sa minute.
    host.http.fail(
        HttpMethod::Get,
        "/System/Info/Public",
        crate::host::TransportError::Unreachable,
    );
    server.server_closes(1001);
    host.advance(5_000);
    assert_eq!(states(&heard), ["restarting"]);
    // Il redémarre : 200 sans `Id`, puis son `Id`.
    host.http
        .json(HttpMethod::Get, "/System/Info/Public", 200, r#"{"Version":"10.11.11"}"#);
    host.advance(1_000);
    assert_eq!(states(&heard), ["restarting", "starting"]);
    host.http
        .json(HttpMethod::Get, "/System/Info/Public", 200, r#"{"Id":"abc"}"#);
    host.advance(1_000);
    assert_eq!(states(&heard), ["restarting", "starting", "up"]);
    let after = ask(&host, "liveHealth");
    assert_eq!(after["data"]["health"]["recoveries"], 1);
    assert_eq!(after["data"]["view"]["phase"], "recovering");
    // La socket a été rouverte entre-temps.
    assert!(host.sockets.attempts().len() >= 2);
}

#[test]
fn a_lost_jellyfin_is_down_after_two_failed_probes() {
    let (host, heard) = started();
    host.http.fail(
        HttpMethod::Get,
        "/System/Info/Public",
        crate::host::TransportError::Unreachable,
    );
    host.sockets.refuse_next(crate::host::SocketError::Unreachable);
    host.sockets.last().unwrap().server_closes(1006);
    host.advance(4_000);
    let last = heard.borrow().last().cloned().unwrap();
    assert_eq!(last["type"], "jellyfinHealth");
    assert_eq!(last["health"]["state"], "down");
    assert!(last["health"]["outageSeenAt"].is_number());
}

#[test]
fn nothing_is_held_without_a_session_and_stopping_closes_the_socket() {
    assert_eq!(
        ask(&TestHost::new(), "liveStart"),
        json!({ "status": "refused", "code": "no_session" })
    );

    let (host, _) = started();
    let socket = host.sockets.last().unwrap();
    assert_eq!(ask(&host, "liveStop")["data"]["running"], false);
    host.settle();
    assert!(socket.closed().is_some());
    host.advance(120_000);
    assert_eq!(host.sockets.attempts().len(), 1, "une veille arrêtée ne rouvre rien");
}

/// Les messages RÉELS de la socket d'un compte (`core/contract/jellyfin/library/socket_messages.json`,
/// relevés sur un Jellyfin 10.11 jetable pendant des écritures du compte).
fn recorded_messages() -> Vec<String> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/jellyfin/library/socket_messages.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(file["source"].as_str().unwrap().starts_with("enregistré"));
    file["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(Value::to_string)
        .collect()
}

#[test]
fn the_messages_of_a_real_jellyfin_socket_are_understood() {
    let (host, heard) = started();
    let server = host.sockets.last().unwrap();
    let messages = recorded_messages();
    assert!(messages.len() >= 3);
    for message in &messages {
        server.server_sends(message);
        host.advance(2_500);
    }
    // Le `ForceKeepAlive` de l'ouverture a sa réponse ; chaque écriture du compte fait rafraîchir ses rangées.
    assert_eq!(server.sent_texts()[0], r#"{"MessageType":"KeepAlive"}"#);
    let updates: Vec<Value> = heard
        .borrow()
        .iter()
        .filter(|event| event["type"] == "homeUpdate")
        .cloned()
        .collect();
    assert_eq!(updates.len(), messages.len() - 1);
    assert!(
        updates
            .iter()
            .all(|event| event["userId"] == TEST_USER_ID && event["carousels"][0] == "watched")
    );

    // Les mêmes, d'un seul coup : un seul rafraîchissement (anti-doublon de deux secondes).
    let (burst, heard) = started();
    for message in &messages {
        burst.sockets.last().unwrap().server_sends(message);
    }
    burst.settle();
    assert_eq!(heard.borrow().len(), 1);
}

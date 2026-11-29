//! Ce que le serveur de la session déclare, suivi au fil de la session.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::host::{HttpMethod, TransportError};

fn capability_events(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "capabilities" {
            sink.borrow_mut().push(event);
        }
    });
    events
}

#[test]
fn in_direct_mode_there_is_no_server_and_that_is_a_fact() {
    let host = TestHost::with_direct_session();
    let capabilities = host.context().capabilities;
    assert!(capabilities.settled() && !capabilities.known());
    assert!(!capabilities.server_has("reco.trending"));
    assert!(host.http.requests().is_empty(), "aucune configuration à demander");
    let view = host.ask(json!({ "domain": "capabilities", "type": "features" }));
    assert_eq!(view["data"]["settled"], true);
}

#[test]
fn with_a_server_nothing_is_shown_until_its_configuration_answers() {
    let host = TestHost::new();
    let events = capability_events(&host);
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["reco.trending","future.thing","jellyfin.health"]}"#,
    );
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    host.platform.set_item("tentacle_token", "jeton-factice-de-test");
    host.platform
        .set_item("tentacle_user", r#"{"Id":"u1","Name":"Knaoxtest"}"#);

    // Quand la session s'annonce, le serveur n'a pas encore dit ce qu'il sait
    // faire : ni la fonction, ni son absence.
    let context = host.context();
    let settled_at_session: Rc<RefCell<Option<bool>>> = Rc::default();
    let (sink, watched) = (settled_at_session.clone(), context.capabilities.clone());
    host.core().subscribe(move |event| {
        if event.contains(r#""domain":"session","type":"changed""#) {
            *sink.borrow_mut() = Some(watched.settled());
        }
    });
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["mode"], "server");
    assert_eq!(*settled_at_session.borrow(), Some(false));

    host.settle();
    assert!(context.capabilities.settled() && context.capabilities.known());
    assert_eq!(context.capabilities.server(), vec!["reco.trending", "jellyfin.health"]);
    assert!(context.capabilities.server_has("reco.trending"));
    assert_eq!(events.borrow().len(), 1);
    assert_eq!(events.borrow()[0]["type"], "changed");
    assert_eq!(events.borrow()[0]["settled"], true);
    assert_eq!(
        host.http.last().unwrap().header_value("Authorization"),
        Some("Bearer jeton-factice-de-test")
    );
}

#[test]
fn a_server_that_does_not_answer_has_no_capability_and_that_is_settled() {
    let host = TestHost::new();
    host.http.fail(HttpMethod::Get, "/api/config", TransportError::Timeout);
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    host.platform
        .set_item("tentacle_user", r#"{"Id":"u1","Name":"Knaoxtest"}"#);
    host.ask(json!({ "domain": "session", "type": "restore" }));
    let capabilities = host.context().capabilities;
    assert!(capabilities.settled() && !capabilities.known());
    assert!(capabilities.server().is_empty(), "rien n'est deviné");

    // Le serveur revient : une relecture demandée le constate.
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"version":"1.31.0"}"#);
    let refreshed = host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    assert_eq!(refreshed["data"]["settled"], true);
    assert!(capabilities.known() && capabilities.server_has("reco.trending"));
    assert!(
        !capabilities.server_has("watchTogether.typing"),
        "un serveur 1.31.0 n'a pas ce qu'apporte la 1.31.1"
    );
}

#[test]
fn logging_out_forgets_what_the_server_declared() {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"version":"1.50.0"}"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    assert!(host.context().capabilities.server_has("sessions.groupChat"));
    host.ask(json!({ "domain": "session", "type": "logout" }));
    assert!(!host.context().capabilities.server_has("sessions.groupChat"));
    assert!(host.context().capabilities.settled());
}

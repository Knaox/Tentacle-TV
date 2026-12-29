//! Ce que le serveur annonce au compte, et le rattrapage après une coupure — le canal de bout en bout, sur des doublures.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

type Heard = Rc<RefCell<Vec<Value>>>;

/// Les évènements d'un domaine, sans leur domaine.
fn listen(host: &TestHost, domain: &'static str) -> Heard {
    let heard: Heard = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let mut event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == domain {
            event.as_object_mut().unwrap().remove("domain");
            sink.borrow_mut().push(event);
        }
    });
    heard
}

fn started() -> TestHost {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    host.ask(json!({ "domain": "library", "type": "liveStart" }));
    host.settle();
    host
}

fn says(host: &TestHost, message: Value) {
    host.sockets.last().unwrap().server_sends(&message.to_string());
    host.settle();
}

fn stale(about: &[&str]) -> Value {
    json!({ "type": "stale", "about": about, "titles": null, "names": null, "here": false })
}

#[test]
fn a_right_changed_elsewhere_forgets_what_was_kept_and_rereads_the_rows() {
    let host = started();
    let (fresh, rows) = (listen(&host, "freshness"), listen(&host, "library"));
    says(&host, json!({ "type": "rights:changed" }));
    // Les rangées d'abord : une page relue sur « droits » ne se relit pas une seconde fois.
    assert_eq!(rows.borrow()[0]["type"], "homeUpdate");
    assert_eq!(fresh.borrow().last().unwrap(), &json!({ "type": "rights" }));
}

#[test]
fn a_right_changed_elsewhere_has_the_kept_titles_judged_again() {
    let host = started();
    // Sans titre gardé, il n'y a rien à juger : la demande ne part pas, et rien ne casse.
    says(&host, json!({ "type": "rights:changed" }));
    let asked = host.http.requests();
    assert!(
        asked
            .iter()
            .all(|request| !request.url.contains("/api/library/visibility"))
    );
}

#[test]
fn the_family_that_moved_elsewhere_is_told_and_reread() {
    let host = started();
    let (fresh, family) = (listen(&host, "freshness"), listen(&host, "family"));
    says(&host, json!({ "type": "family:update", "scope": "invitations" }));
    assert_eq!(*family.borrow(), [json!({ "type": "changed" })]);
    assert_eq!(*fresh.borrow(), [stale(&["family", "rights", "avatars"])]);
}

#[test]
fn a_setting_saved_on_another_device_rereads_its_block() {
    let host = started();
    host.http.json(
        HttpMethod::Get,
        "/api/preferences/still-watching",
        200,
        r#"{"stored":true,"settings":{"enabled":true,"afterMs":5400000,"countdownMs":30000}}"#,
    );
    let fresh = listen(&host, "freshness");
    for scope in ["home-layout", "reco-settings", "hints", "still-watching"] {
        says(&host, json!({ "type": "preferences:update", "scope": scope }));
    }
    assert_eq!(
        *fresh.borrow(),
        [
            stale(&["home"]),
            stale(&["preferences", "recommendations", "home"]),
            stale(&["preferences"]),
            stale(&["preferences"]),
        ]
    );
}

#[test]
fn a_channel_that_fell_by_itself_catches_up_when_it_reopens() {
    let host = started();
    let (fresh, rows) = (listen(&host, "freshness"), listen(&host, "library"));
    host.sockets.last().unwrap().server_closes(1006);
    host.advance(1_000);
    let carousels: Vec<Value> = rows
        .borrow()
        .iter()
        .filter(|event| event["type"] == "homeUpdate")
        .map(|event| event["carousels"].clone())
        .collect();
    assert_eq!(
        carousels,
        [
            json!([
                "continue_watching",
                "recently_added",
                "watched",
                "watchlist",
                "favorites"
            ]),
            json!(["notifications"]),
        ]
    );
    let about: Vec<Value> = fresh.borrow().iter().map(|event| event["about"].clone()).collect();
    assert!(about.contains(&json!(["family", "rights", "avatars"])) && about.contains(&json!(["home"])));
}

#[test]
fn the_first_opening_and_the_return_to_the_app_leave_the_rows_alone() {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    let rows = listen(&host, "library");
    let ask = |kind: &str| {
        host.ask(json!({ "domain": "library", "type": kind }));
        host.settle();
    };
    ask("liveStart");
    assert!(rows.borrow().is_empty(), "la première ouverture n'a rien manqué");
    ask("liveStop");
    ask("liveStart");
    let carousels: Vec<Value> = rows.borrow().iter().map(|event| event["carousels"].clone()).collect();
    assert_eq!(
        carousels,
        [json!(["notifications"])],
        "les écrans se relisent d'eux-mêmes au retour"
    );
}

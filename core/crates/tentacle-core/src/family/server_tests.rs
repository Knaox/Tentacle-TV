//! La Famille du serveur par le moteur : la vue d'ensemble, un geste par sa route, un refus nommé.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const OVERVIEW: &str = r#"{"account":{"reviewAccount":false,"personalSession":true},"switches":{"families":true,"guests":true},
  "family":{"role":"owner","owner":{"userId":"u1","name":"Léa"},"profiles":[],"rights":{"manageMembers":true,"createGuests":true,"manageGuests":"all"}},
  "incoming":[]}"#;

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    host.ask(intent)
}

#[test]
fn the_server_family_comes_with_what_the_screen_offers() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/family", 200, OVERVIEW);
    let reply = ask(&host, json!({ "type": "serverFamily" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["overview"]["family"]["owner"]["name"], "Léa");
    assert_eq!(reply["data"]["reading"]["viewerRole"], "owner");
    // Sans `limits` (serveur d'avant `family.profilesLimit`) : les plafonds du contrat.
    assert_eq!(reply["data"]["limits"], json!({ "maxProfiles": 6, "maxGuests": 3 }));
}

#[test]
fn the_limits_in_force_come_from_the_server() {
    let host = TestHost::with_server_session();
    let mut overview: Value = serde_json::from_str(OVERVIEW).expect("vue d'ensemble");
    overview["limits"] = json!({ "maxProfiles": 4, "maxGuests": 2 });
    host.http
        .json(HttpMethod::Get, "/api/family", 200, &overview.to_string());
    let reply = ask(&host, json!({ "type": "serverFamily" }));
    assert_eq!(reply["data"]["limits"], json!({ "maxProfiles": 4, "maxGuests": 2 }));
}

#[test]
fn a_server_without_the_family_has_none_without_error() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/family", 404, "{}");
    let reply = ask(&host, json!({ "type": "serverFamily" }));
    assert_eq!(reply["data"], Value::Null, "{reply}");
}

#[test]
fn a_gesture_goes_by_its_route_and_its_refusal_keeps_its_name() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Delete,
        "/api/family",
        403,
        r#"{"error":"family.not_owner"}"#,
    );
    let reply = ask(&host, json!({ "type": "serverCall", "name": "dissolve" }));
    assert_eq!(
        (&reply["status"], &reply["code"]),
        (&json!("refused"), &json!("family.not_owner"))
    );
    // Une route que le contrat ne connaît pas : rien ne part.
    let unknown = ask(&host, json!({ "type": "serverCall", "name": "inconnue" }));
    assert_eq!(unknown["code"], "family_route_unknown");
}

#[test]
fn without_a_server_there_is_no_server_family() {
    let host = TestHost::with_direct_session();
    let reply = ask(&host, json!({ "type": "serverFamily" }));
    assert_eq!(
        (&reply["status"], &reply["code"]),
        (&json!("refused"), &json!("no_server"))
    );
}

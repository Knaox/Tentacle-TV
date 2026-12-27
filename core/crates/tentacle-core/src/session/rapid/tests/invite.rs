//! L'appareil CONNECTÉ montre un code : l'invitation, qui l'a lue, la réponse, l'écran quitté.

use serde_json::{Value, json};

use super::{body_of, events};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const REQUEST_ID: &str = "0123456789abcdef0123456789abcdef";
const INVITED: &str = r#"{"inviteId":"invitation-1","code":"482913","pass":"temoin-factice","expiresIn":180,"interval":2,
    "serverId":"serveur-1","serverName":"Maison","addresses":["https://tv.exemple.test","http://192.168.1.20:3000"]}"#;
const WAITING: &str = r#"{"status":"waiting","interval":2}"#;

fn computer(capabilities: &Value, features: &Value) -> TestHost {
    let host = TestHost::with_server_session();
    let config = json!({ "version": "1.61.0", "capabilities": capabilities, "features": { "quickConnect": features } });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

fn inviting() -> TestHost {
    let host = computer(
        &json!(["account.quickConnect", "account.quickConnectInvite"]),
        &json!({ "enabled": true, "account": true, "relay": true }),
    );
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/invite", 200, INVITED);
    host
}

fn asked() -> String {
    json!({ "status": "asked", "interval": 2, "request": { "requestId": REQUEST_ID, "kind": "mobile", "deviceName": "iPhone de Léa",
        "grants": "account", "origin": "local", "via": "server", "keyVerified": true, "administrator": false } })
    .to_string()
}

fn ask(host: &TestHost, kind: &str) -> Value {
    host.ask(json!({ "domain": "rapid", "type": kind }))
}

fn told(events: &std::rc::Rc<std::cell::RefCell<Vec<Value>>>) -> Vec<String> {
    events
        .borrow()
        .iter()
        .map(|event| event["type"].as_str().unwrap_or_default().to_owned())
        .collect()
}

const STATUS: &str = "/api/quick-connect/invite/status";
const CANCEL: &str = "/api/quick-connect/invite/cancel";

#[test]
fn the_computer_shows_a_code_learns_who_read_it_and_confirms() {
    let host = inviting();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, STATUS, 200, WAITING);
    host.http.json(HttpMethod::Post, STATUS, 200, &asked());
    let shown = ask(&host, "invite");
    assert_eq!(shown["data"]["outcome"], "open");
    assert_eq!(shown["data"]["code"], "482913");
    assert_eq!(shown["data"]["expiresIn"], 180);
    assert_eq!(shown["data"]["serverName"], "Maison");
    assert!(shown["data"]["qr"]["size"].as_u64().is_some_and(|size| size < 70));
    // Le témoin et l'identifiant ne sortent pas du moteur : rien à recopier ni à journaliser par mégarde.
    let said = shown.to_string();
    assert!(
        !said.contains("temoin-factice") && !said.contains("invitation-1"),
        "{said}"
    );

    host.advance(2_000);
    assert!(told(&seen).is_empty(), "personne n'a encore lu le code");
    assert_eq!(body_of(&host, STATUS), json!({ "inviteId": "invitation-1" }));
    host.advance(2_000);
    assert_eq!(told(&seen), ["asked"]);
    assert_eq!(seen.borrow()[0]["request"]["deviceName"], "iPhone de Léa");
    assert_eq!(seen.borrow()[0]["request"]["keyVerified"], true);
    host.advance(10_000);
    assert_eq!(told(&seen), ["asked"], "dit une seule fois");

    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        200,
        r#"{"approved":true,"deviceName":"iPhone de Léa"}"#,
    );
    let before = host.http.count(HttpMethod::Post, STATUS);
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "approve", "requestId": REQUEST_ID }))["data"],
        json!({ "outcome": "done", "deviceName": "iPhone de Léa" })
    );
    // Confirmée : plus de relevé, et surtout pas « finie » d'une demande qui vient d'aboutir.
    host.advance(400_000);
    assert_eq!(told(&seen), ["asked"]);
    assert_eq!(host.http.count(HttpMethod::Post, STATUS), before);
    ask(&host, "inviteCancel");
    assert_eq!(host.http.count(HttpMethod::Post, CANCEL), 0, "rien à fermer");
}

#[test]
fn an_answer_that_did_not_leave_keeps_the_question_on_screen() {
    let host = inviting();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, STATUS, 200, &asked());
    ask(&host, "invite");
    host.advance(2_000);
    let approve = json!({ "domain": "rapid", "type": "approve", "requestId": REQUEST_ID });
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        502,
        r#"{"error":"jellyfin_unreachable"}"#,
    );
    assert_eq!(
        host.ask(approve.clone())["data"],
        json!({ "outcome": "refused", "code": "jellyfin_unreachable", "gone": false })
    );
    let before = host.http.count(HttpMethod::Post, STATUS);
    host.advance(4_000);
    assert_eq!(
        host.http.count(HttpMethod::Post, STATUS),
        before + 2,
        "le relevé a repris"
    );
    // Le téléphone n'attend plus : la demande n'existe plus chez le serveur.
    host.http.json(HttpMethod::Post, STATUS, 200, r#"{"status":"ended"}"#);
    host.advance(2_000);
    assert_eq!(told(&seen), ["asked", "inviteEnded"]);
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        404,
        r#"{"error":"unknown_code"}"#,
    );
    assert_eq!(host.ask(approve)["data"]["code"], "unknown_code");
}

#[test]
fn an_expired_code_is_told_and_a_mute_server_ends_it_too() {
    let host = inviting();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, STATUS, 200, WAITING);
    host.http.json(HttpMethod::Post, STATUS, 200, r#"{"status":"ended"}"#);
    ask(&host, "invite");
    host.advance(4_000);
    assert_eq!(told(&seen), ["inviteEnded"]);
    let polls = host.http.count(HttpMethod::Post, STATUS);
    host.advance(60_000);
    assert_eq!(
        host.http.count(HttpMethod::Post, STATUS),
        polls,
        "finie : rien ne tourne"
    );

    // Le serveur ne répond plus : une panne passagère ne compte pas, l'invitation s'éteint d'elle-même.
    let host = inviting();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, STATUS, 500, "{}");
    ask(&host, "invite");
    host.advance(300_000);
    assert!(told(&seen).is_empty());
    host.advance(20_000);
    assert_eq!(told(&seen), ["inviteEnded"]);
}

#[test]
fn leaving_the_screen_closes_the_invitation_and_a_new_one_closes_the_old() {
    let host = inviting();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, STATUS, 200, WAITING);
    host.http.json(HttpMethod::Post, CANCEL, 200, r#"{"cancelled":true}"#);
    ask(&host, "invite");
    ask(&host, "invite");
    assert_eq!(host.http.count(HttpMethod::Post, CANCEL), 1);
    ask(&host, "inviteCancel");
    assert_eq!(host.http.count(HttpMethod::Post, CANCEL), 2);
    assert_eq!(body_of(&host, CANCEL), json!({ "inviteId": "invitation-1" }));
    host.advance(60_000);
    assert_eq!(host.http.count(HttpMethod::Post, STATUS), 0);
    assert!(told(&seen).is_empty());
}

#[test]
fn a_server_without_the_capability_offers_nothing_and_is_asked_nothing() {
    let on = json!({ "enabled": true, "account": true, "relay": true });
    let before = computer(&json!(["account.quickConnect"]), &on);
    let entry = ask(&before, "entry");
    assert_eq!(
        (&entry["data"]["available"], &entry["data"]["invite"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        ask(&before, "invite"),
        json!({ "status": "refused", "code": "rapid_unavailable" })
    );
    assert_eq!(before.http.count(HttpMethod::Post, "/api/quick-connect/invite"), 0);
    let direct = TestHost::with_direct_session();
    assert_eq!(
        ask(&direct, "invite"),
        json!({ "status": "refused", "code": "rapid_unavailable" })
    );

    let both = json!(["account.quickConnect", "account.quickConnectInvite"]);
    assert_eq!(ask(&computer(&both, &on), "entry")["data"]["invite"], true);
    // Les sessions de compte coupées par l'administration : un téléphone serait refusé, rien ne l'invite.
    let off = json!({ "enabled": true, "account": false, "relay": true });
    assert_eq!(ask(&computer(&both, &off), "entry")["data"]["invite"], false);
}

#[test]
fn a_refusal_is_said_by_its_code() {
    let host = computer(
        &json!(["account.quickConnect", "account.quickConnectInvite"]),
        &json!({ "enabled": true, "account": true, "relay": true }),
    );
    for (status, code) in [
        (403, "personal_session_required"),
        (403, "demo_account"),
        (429, "too_many_requests"),
    ] {
        let body = json!({ "error": code }).to_string();
        host.http
            .json(HttpMethod::Post, "/api/quick-connect/invite", status, &body);
        assert_eq!(
            ask(&host, "invite")["data"],
            json!({ "outcome": "refused", "code": code })
        );
    }
}

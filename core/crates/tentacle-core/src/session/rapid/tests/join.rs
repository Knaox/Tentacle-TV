//! Le TÉLÉPHONE lit le code d'un appareil connecté : son QR code, ou ses six chiffres.

use serde_json::{Value, json};

use super::super::codes::{base64url, verifier_of};
use super::super::invite_link::{InviteLink, build, parse, phone_addresses, proof};
use super::{PENDING, SERVER, body_of, device, events, proof as server_proof, sealed, told};
use crate::host::testing::{FakeSealedBox, TestHost, json_response};
use crate::host::{HttpMethod, Platform};
use crate::parity;

const JOIN: &str = "/api/quick-connect/join";
const CLAIM: &str = "/api/quick-connect/claim";
const JOINED: &str = r#"{"expiresIn":120,"interval":2,"serverId":"serveur-1","serverName":"Maison"}"#;

fn link(addresses: &[&str]) -> InviteLink {
    InviteLink {
        code: "482913".to_owned(),
        pass: "temoin-factice".to_owned(),
        server_id: "serveur-1".to_owned(),
        addresses: addresses.iter().map(|address| (*address).to_owned()).collect(),
    }
}

fn phone() -> TestHost {
    device(Platform::Mobile, "iPhone de Léa", "Tentacle TV - Mobile")
}

fn join(host: &TestHost, input: &str, server_url: Option<&str>) -> Value {
    host.ask(json!({ "domain": "rapid", "type": "join", "input": input, "serverUrl": server_url }))
}

fn account(addresses: &[&str]) -> Value {
    json!({ "session": "account", "AccessToken": "jeton-de-compte", "DeviceId": "appareil-du-serveur",
        "User": { "Id": "22222222222222222222222222222222", "Name": "Léa" }, "server": server_proof(addresses) })
}

#[test]
fn the_qr_code_is_read_the_key_is_proven_and_the_session_opens_once_confirmed() {
    let host = phone();
    let seen = events(&host);
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"serveur-1"}"#);
    host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
    host.http.json(HttpMethod::Post, CLAIM, 200, PENDING);
    host.http
        .json(HttpMethod::Post, CLAIM, 200, &sealed(&account(&[SERVER])));
    let read = join(&host, &build(&link(&[SERVER])), None);
    assert_eq!(
        read["data"],
        json!({ "serverName": "Maison", "serverUrl": SERVER, "expiresIn": 120 })
    );

    let asked = body_of(&host, JOIN);
    let key = base64url(&FakeSealedBox::KEY);
    assert_eq!((&asked["code"], &asked["kind"]), (&json!("482913"), &json!("mobile")));
    assert_eq!(
        (&asked["deviceName"], &asked["key"]),
        (&json!("iPhone de Léa"), &json!(key))
    );
    let verifier = asked["verifier"].as_str().unwrap();
    assert_eq!(
        asked["proof"].as_str(),
        proof("temoin-factice", "482913", verifier, Some(&key)).as_deref()
    );
    // Ni le témoin, ni le secret ne partent ; rien n'est dans une adresse.
    assert!(!asked.to_string().contains("temoin-factice") && asked.get("secret").is_none());
    assert!(
        host.http
            .urls()
            .iter()
            .all(|url| !url.contains("482913") && !url.contains("temoin"))
    );

    host.advance(2_000);
    assert!(told(&seen).is_empty(), "l'ordinateur n'a pas confirmé");
    assert_eq!(host.platform.item("tentacle_token"), None);
    assert_eq!(verifier_of(body_of(&host, CLAIM)["secret"].as_str().unwrap()), verifier);
    host.advance(2_000);
    assert_eq!(told(&seen), ["session:changed", "rapid:approved"]);
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some("jeton-de-compte"));
    assert_eq!(host.platform.item("tentacle_server_url").as_deref(), Some(SERVER));
}

#[test]
fn six_typed_digits_need_a_known_server_and_carry_no_proof() {
    let host = phone();
    host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
    host.http.json(HttpMethod::Post, CLAIM, 200, PENDING);
    assert_eq!(
        join(&host, "482 913", None),
        json!({ "status": "refused", "code": "rapid_no_server" })
    );
    // Ni le code d'un autre appareil par le relais, ni une faute, ni le QR code d'un appareil à valider.
    for input in ["48291", "K7QF-2M9H", "https://tentacle.test/c#v=1&c=482913", ""] {
        assert_eq!(join(&host, input, Some(SERVER))["code"], "rapid_bad_code", "{input}");
    }
    assert_eq!(host.http.count(HttpMethod::Post, JOIN), 0);
    assert_eq!(
        join(&host, "482 913", Some("https://tentacle.test/"))["data"]["serverUrl"],
        SERVER
    );
    let asked = body_of(&host, JOIN);
    assert_eq!(asked["code"], "482913");
    assert!(asked.get("proof").is_none());
    // L'écran est quitté : plus aucun relevé.
    host.ask(json!({ "domain": "rapid", "type": "cancel" }));
    host.advance(30_000);
    assert_eq!(host.http.count(HttpMethod::Post, CLAIM), 0);
}

#[test]
fn denied_expired_or_never_confirmed_is_told_as_for_a_shown_code() {
    for (reply, state) in [
        (r#"{"status":"denied"}"#, "rapid:denied"),
        (r#"{"status":"expired"}"#, "rapid:expired"),
    ] {
        let host = phone();
        let seen = events(&host);
        host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
        host.http.json(HttpMethod::Post, CLAIM, 200, reply);
        join(&host, "482913", Some(SERVER));
        host.advance(2_000);
        assert_eq!(told(&seen), [state]);
        assert_eq!(host.platform.item("tentacle_token"), None);
    }
}

#[test]
fn a_session_in_the_clear_is_refused() {
    let host = phone();
    let seen = events(&host);
    host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
    let clear = json!({ "status": "approved", "delivered": account(&[SERVER]) }).to_string();
    host.http.json(HttpMethod::Post, CLAIM, 200, &clear);
    join(&host, "482913", Some(SERVER));
    host.advance(2_000);
    assert_eq!(told(&seen), ["rapid:failed"]);
    assert_eq!(host.platform.item("tentacle_token"), None);
}

#[test]
fn each_refusal_of_the_server_has_its_name() {
    for (status, error, code) in [
        (404, "unknown_code", "rapid_code_unknown"),
        (409, "already_used", "rapid_code_used"),
        (409, "key_mismatch", "rapid_key_mismatch"),
        (403, "disabled", "rapid_disabled"),
        (403, "account_sessions_unavailable", "rapid_account_unavailable"),
        (429, "too_many_requests", "rapid_rate_limited"),
        (404, "not_available", "rapid_unavailable"),
        (500, "autre", "server_error"),
    ] {
        let host = phone();
        host.http
            .json(HttpMethod::Post, JOIN, status, &json!({ "error": error }).to_string());
        assert_eq!(
            join(&host, "482913", Some(SERVER)),
            json!({ "status": "refused", "code": code })
        );
    }
}

#[test]
fn the_address_is_the_first_where_the_announced_server_answers() {
    let input = build(&link(&["https://tv.exemple.test", "http://192.168.1.20:3000"]));
    // La publique ne répond pas (box sans retour de boucle) : celle de la maison.
    let host = phone();
    host.http.handle(|request| {
        let config = request.url.ends_with("/api/config");
        config.then(|| {
            if request.url.starts_with("http://192.168.1.20:3000/") {
                Ok(json_response(200, r#"{"serverId":"serveur-1"}"#))
            } else {
                Ok(json_response(502, "{}"))
            }
        })
    });
    host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
    assert_eq!(
        join(&host, &input, None)["data"]["serverUrl"],
        "http://192.168.1.20:3000"
    );
    // Les deux répondent : la publique, la seule qui vaille encore dehors.
    let host = phone();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"serveur-1"}"#);
    host.http.json(HttpMethod::Post, JOIN, 200, JOINED);
    assert_eq!(
        join(&host, &input, None)["data"]["serverUrl"],
        "https://tv.exemple.test"
    );
    // Un autre serveur y répond, ou personne : rien ne part.
    let host = phone();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"un-autre"}"#);
    assert_eq!(
        join(&host, &input, None),
        json!({ "status": "refused", "code": "rapid_server_unreachable" })
    );
    assert_eq!(host.http.count(HttpMethod::Post, JOIN), 0);
}

#[test]
fn the_link_reads_as_it_was_written_and_nothing_else_does() {
    let whole = link(&["https://tv.exemple.test/tentacle", "http://192.168.1.20:3000"]);
    let text = build(&whole);
    assert_eq!(
        text,
        "tentacle://quick-connect#v=1&i=482913&p=temoin-factice&s=serveur-1&u=https%3A%2F%2Ftv.exemple.test%2Ftentacle&u=http%3A%2F%2F192.168.1.20%3A3000"
    );
    assert_eq!(parse(&text), Some(whole));
    for wrong in [
        "tentacle://quick-connect#v=1&c=482913",
        "tentacle://quick-connect#v=2&i=482913&p=t&s=x&u=https://a.test",
        "tentacle://quick-connect#v=1&i=48291&p=t&s=x&u=https://a.test",
        "tentacle://quick-connect#v=1&i=482913&s=x&u=https://a.test",
        "tentacle://quick-connect#v=1&i=482913&p=t&s=x",
        "tentacle://quick-connect#v=1&i=482913&p=t&s=x&u=ftp://a.test",
        "https://tentacletv.app/c#v=1&i=482913&p=t&s=x&u=https://a.test",
        "482913",
    ] {
        assert_eq!(parse(wrong), None, "{wrong}");
    }
}

#[test]
fn one_scanner_and_what_to_do_with_what_it_reads() {
    let host = phone();
    let scan = |text: &str| host.ask(json!({ "domain": "rapid", "type": "scan", "text": text }))["data"].clone();
    // Où l'invitation connecterait : ce que l'app montre avant de suivre un lien venu d'ailleurs.
    let home = "http://192.168.1.20:3000";
    assert_eq!(
        scan(&build(&link(&[SERVER, home]))),
        json!({ "outcome": "invite", "serverUrls": [SERVER, home] })
    );
    // Une adresse qui se déguise en une autre n'en est pas une.
    let disguised = "https://tentacle.test@ailleurs.test";
    assert_eq!(scan(&build(&link(&[disguised]))), json!({ "outcome": "unknown" }));
    assert_eq!(
        scan(&build(&link(&[disguised, SERVER]))),
        json!({ "outcome": "invite", "serverUrls": [SERVER] })
    );
    assert_eq!(
        scan("https://tentacle.test/c#v=1&c=482913&s=serveur-1"),
        json!({ "outcome": "request", "serverUrl": SERVER })
    );
    assert_eq!(
        scan("tentacle://quick-connect#v=1&c=482913"),
        json!({ "outcome": "request", "serverUrl": null })
    );
    assert_eq!(scan("https://exemple.test/menu"), json!({ "outcome": "unknown" }));
}

#[test]
fn the_qr_code_names_addresses_a_phone_can_reach() {
    let told = |list: &[&str], own: &str| {
        let list: Vec<String> = list.iter().map(|address| (*address).to_owned()).collect();
        phone_addresses(&list, own)
    };
    // La publique d'abord, d'où qu'elle vienne ; la même adresse une seule fois.
    assert_eq!(
        told(&["http://192.168.1.20:3000"], "https://tv.exemple.test/"),
        ["https://tv.exemple.test", "http://192.168.1.20:3000"]
    );
    assert_eq!(
        told(&["https://tv.exemple.test"], "https://TV.exemple.test:443"),
        ["https://tv.exemple.test"]
    );
    // Le serveur sur la machine même : son adresse locale à elle ne vaut rien pour un téléphone.
    for own in [
        "http://localhost:3000",
        "http://127.0.0.1:3000",
        "http://[::1]:3000",
        "",
    ] {
        assert!(told(&[], own).is_empty(), "{own}");
        assert_eq!(told(&["http://192.168.1.20:3000"], own), ["http://192.168.1.20:3000"]);
    }
    assert_eq!(told(&["https://a.test", "https://b.test"], "https://c.test").len(), 2);
}

#[test]
fn the_proof_is_the_one_the_server_checks() {
    let cases = parity::load::<Value, Value>("session/rapid_invite_proof.cases.json");
    assert!(cases.len() >= 5, "le jeu de cas communs est trop mince");
    for case in cases {
        let field = |name: &str| case.input.get(name).and_then(Value::as_str);
        let made = proof(
            field("pass").unwrap(),
            field("code").unwrap(),
            field("verifier").unwrap(),
            field("key"),
        );
        parity::assert_same_json(&json!({ "proof": made }), &case.expected, &case.name);
    }
}

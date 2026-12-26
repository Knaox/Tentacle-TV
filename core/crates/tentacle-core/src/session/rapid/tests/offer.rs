//! Ce que le nouvel appareil lit d'un serveur avant de demander un code (I-14) :
//! l'entrée n'existe que là où la connexion rapide existe, et le QR porte le serveur.

use serde_json::json;

use super::{INITIATED, PENDING, SERVER, device, start};
use crate::host::{HttpMethod, Platform};

fn offer(config: Option<serde_json::Value>) -> serde_json::Value {
    let host = device(Platform::Desktop, "Mac", "Tentacle TV - Desktop");
    if let Some(config) = config {
        host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    }
    host.ask(json!({ "domain": "rapid", "type": "offer", "serverUrl": format!("{SERVER}/") }))["data"].clone()
}

fn quick(enabled: bool, account: bool) -> serde_json::Value {
    json!({ "enabled": enabled, "account": account, "relay": false })
}

#[test]
fn the_entry_needs_the_declared_capability_and_the_account_switch() {
    let declared = json!(["account.quickConnect"]);
    assert_eq!(
        offer(Some(
            json!({ "capabilities": declared, "features": { "quickConnect": quick(true, true) } })
        )),
        true
    );
    // Coupée par l'administration, ou fermée aux sessions de compte : pas d'entrée.
    assert_eq!(
        offer(Some(
            json!({ "capabilities": declared, "features": { "quickConnect": quick(false, true) } })
        )),
        false
    );
    assert_eq!(
        offer(Some(
            json!({ "capabilities": declared, "features": { "quickConnect": quick(true, false) } })
        )),
        false
    );
    // Un serveur qui ne la déclare pas (le serveur 1.50.0 de Tentacle-TV), un serveur muet, injoignable.
    assert_eq!(
        offer(Some(
            json!({ "capabilities": ["reco.trending"], "features": { "quickConnect": quick(true, true) } })
        )),
        false
    );
    assert_eq!(offer(Some(json!({ "version": "1.20.0" }))), false);
    assert_eq!(offer(None), false);
}

#[test]
fn the_ways_in_say_both_senses_at_once() {
    let ways = |capabilities: serde_json::Value, account: bool| {
        let host = device(Platform::Mobile, "iPhone", "Tentacle TV - Mobile");
        let config = json!({ "capabilities": capabilities, "features": { "quickConnect": quick(true, account) } });
        host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
        host.ask(json!({ "domain": "rapid", "type": "ways", "serverUrl": SERVER }))["data"].clone()
    };
    let both = json!(["account.quickConnect", "account.quickConnectInvite"]);
    assert_eq!(ways(both.clone(), true), json!({ "showCode": true, "join": true }));
    assert_eq!(
        ways(json!(["account.quickConnect"]), true),
        json!({ "showCode": true, "join": false })
    );
    assert_eq!(ways(both, false), json!({ "showCode": false, "join": false }));
    assert_eq!(ways(json!([]), true), json!({ "showCode": false, "join": false }));
}

fn link_with(public_url: Option<&str>) -> String {
    let host = device(Platform::Desktop, "Mac", "Tentacle TV - Desktop");
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &json!({ "publicUrl": public_url }).to_string(),
    );
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/claim", 200, PENDING);
    start(&host)["data"]["link"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn the_qr_names_the_public_https_link_else_the_address_in_use_never_the_site() {
    let link = link_with(Some("https://films.exemple.fr/"));
    assert!(link.starts_with("https://films.exemple.fr/c#v=1&c=482913&k="), "{link}");
    // Un lien public sans HTTPS (ou absent) : l'adresse par laquelle l'appareil parle au serveur.
    assert!(link_with(Some("http://192.168.1.20:3000")).starts_with("https://tentacle.test/c#v=1&c=482913"));
    assert!(link_with(None).starts_with("https://tentacle.test/c#v=1&c=482913"));
    assert!(!link_with(None).contains("tentacletv.app"));
}

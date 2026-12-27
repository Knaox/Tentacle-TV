//! LE DROIT DE GARDER et les trente jours : ce que l'appareil retient du compte, et ce qui le fait changer d'avis.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::super::door_engine_tests::kit::Bench;
use super::tell;
use crate::host::HttpMethod;
use crate::host::testing::json_response;

const ABILITIES: &str = "/api/account/abilities";

/// Un téléphone chez un serveur qui dit les droits du compte ; `right` : ce qu'il en dit à cet instant.
fn telling(right: &Rc<Cell<bool>>) -> Bench {
    let bench = Bench::server();
    let http = &bench.host.http;
    let config = r#"{"capabilities":["account.abilities"]}"#;
    http.json(HttpMethod::Get, "/api/config", 200, config);
    http.json(
        HttpMethod::Get,
        "/api/downloads/capabilities",
        200,
        r#"{"downloads":true}"#,
    );
    let read = right.clone();
    http.handle(move |request| {
        let said = json!({ "keepOffline": read.get() }).to_string();
        request.url.ends_with(ABILITIES).then(|| Ok(json_response(200, &said)))
    });
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    tell(&bench, "ios", "wifi", false);
    bench.open(json!({}));
    bench.host.settle();
    bench
}

fn can_keep(bench: &Bench) -> Value {
    bench.ask("surface", json!({}))["canKeep"].clone()
}

/// « Non » parce que Jellyfin tardait à répondre au serveur : le vrai mot revient en quelques secondes.
#[test]
fn a_refusal_out_of_breath_does_not_last() {
    let right = Rc::new(Cell::new(false));
    let bench = telling(&right);
    assert_eq!(can_keep(&bench), json!(false), "dans le doute, refusé");
    right.set(true);
    bench.host.advance(6_000);
    assert_eq!(can_keep(&bench), json!(true));
}

/// Le droit rendu bien plus tard, sans que personne l'annonce : l'app devant le voit en cinq minutes au plus.
#[test]
fn a_right_given_back_is_seen_without_any_word() {
    let right = Rc::new(Cell::new(false));
    let bench = telling(&right);
    bench.host.advance(3_600_000);
    assert_eq!(can_keep(&bench), json!(false));
    right.set(true);
    bench.host.advance(301_000);
    assert_eq!(can_keep(&bench), json!(true));
}

/// Changé pendant que l'app était derrière : elle a manqué l'annonce, et redemande en revenant devant.
#[test]
fn coming_back_in_front_asks_for_the_right_again() {
    let right = Rc::new(Cell::new(true));
    let bench = telling(&right);
    assert_eq!(can_keep(&bench), json!(true));
    tell(&bench, "ios", "wifi", true);
    right.set(false);
    bench.host.advance(120_000);
    assert_eq!(can_keep(&bench), json!(true), "derrière, rien ne se demande");
    tell(&bench, "ios", "wifi", false);
    bench.host.settle();
    assert_eq!(can_keep(&bench), json!(false));
}

/// Retiré par l'administrateur, annoncé aussitôt : le serveur répond encore d'après sa mémoire de trente secondes.
#[test]
fn an_announced_change_is_asked_for_twice() {
    let right = Rc::new(Cell::new(true));
    let bench = telling(&right);
    bench.ask("refreshOfflineVerdicts", json!({}));
    assert_eq!(can_keep(&bench), json!(true), "la réponse d'avant");
    right.set(false);
    bench.host.advance(36_000);
    assert_eq!(can_keep(&bench), json!(false));
}

/// Le droit du compte, dit par le serveur, se retient ; en direct, Jellyfin seul décide.
#[test]
fn what_the_session_sees_follows_the_right_of_the_account() {
    let surface = |bench: &Bench| bench.ask("surface", json!({}));
    let refused = Bench::server();
    let http = &refused.host.http;
    http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"capabilities":["account.abilities"]}"#,
    );
    http.json(
        HttpMethod::Get,
        "/api/account/abilities",
        200,
        r#"{"keepOffline":false}"#,
    );
    http.json(
        HttpMethod::Get,
        "/api/downloads/capabilities",
        200,
        r#"{"downloads":true}"#,
    );
    refused.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    tell(&refused, "ios", "wifi", false);
    refused.open(json!({}));
    refused.ask("refreshOfflineVerdicts", json!({}));
    assert_eq!(
        (&surface(&refused)["visible"], &surface(&refused)["canKeep"]),
        (&json!(false), &json!(false))
    );
    let kept = refused.host.platform.item("tentacle_offline_keep_right");
    assert!(
        kept.is_some_and(|kept| kept.contains("false")),
        "le dernier mot reste pour le hors ligne"
    );

    let direct = Bench::direct();
    direct.host.http.json(
        HttpMethod::Get,
        "/Users/Me",
        200,
        r#"{"Policy":{"EnableContentDownloading":true}}"#,
    );
    tell(&direct, "ios", "wifi", false);
    direct.open(json!({}));
    direct.host.advance(1_000);
    let seen = surface(&direct);
    assert_eq!(
        (&seen["visible"], &seen["canKeep"]),
        (&json!(true), &json!(true)),
        "{seen}"
    );
}

/// En direct, un compte à qui Jellyfin refuse les fichiers ne voit rien du hors ligne : la barre disait « Sur cet
/// appareil » pour rien.
#[test]
fn in_direct_nothing_shows_when_nothing_can_be_kept() {
    let direct = Bench::direct();
    direct.host.http.json(
        HttpMethod::Get,
        "/Users/Me",
        200,
        r#"{"Policy":{"EnableContentDownloading":false,"EnableMediaConversion":true}}"#,
    );
    tell(&direct, "ios", "wifi", false);
    direct.open(json!({}));
    direct.host.advance(1_000);
    let seen = direct.ask("surface", json!({}));
    assert_eq!(
        (&seen["visible"], &seen["canKeep"], &seen["canLight"]),
        (&json!(false), &json!(false), &json!(false)),
        "{seen}"
    );
}

/// En direct, l'app ouverte, quelqu'un d'autre se connecte : son contact et son droit se notent tout de suite. Le
/// serveur coupé une minute plus tard, l'app disait « la session hors ligne a expiré ».
#[test]
fn in_direct_another_account_is_known_as_soon_as_it_signs_in() {
    let direct = Bench::direct();
    let policy = r#"{"Policy":{"EnableContentDownloading":true}}"#;
    direct.host.http.json(HttpMethod::Get, "/Users/Me", 200, policy);
    tell(&direct, "ios", "wifi", false);
    direct.open(json!({}));
    direct.host.advance(1_000);
    let other = json!({ "Id": "b0000000000000000000000000000009", "Name": "Autre" }).to_string();
    direct.host.platform.set_item("tentacle_token", "jeton-de-l-autre");
    direct.host.platform.set_item("tentacle_user", &other);
    direct.host.ask(json!({ "domain": "session", "type": "restore" }));
    direct.ask("list", json!({}));
    direct.host.advance(1_000);
    let photo = direct.ask("sessionCacheGet", json!({}));
    assert_eq!(
        (&photo["profileJson"], &photo["expired"]),
        (&json!(other), &json!(false)),
        "{photo}"
    );
    assert_eq!(direct.ask("surface", json!({}))["canKeep"], json!(true));
}

/// Un compte jamais photographié n'est pas « trop vieux » : ses trente jours commencent, et finissent.
#[test]
fn an_account_never_seen_starts_its_thirty_days() {
    // Jellyfin ne répond pas : rien ne s'apprend de lui.
    let direct = Bench::direct();
    tell(&direct, "android", "wifi", false);
    direct.open(json!({}));
    let expired = || direct.ask("sessionCacheGet", json!({}))["expired"].clone();
    assert_eq!(expired(), json!(false));
    direct.host.advance(30 * 24 * 60 * 60 * 1_000 + 1);
    assert_eq!(expired(), json!(true));
}

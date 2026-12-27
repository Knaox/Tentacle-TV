//! Ce que le moteur fait SEUL à chaque retour : juger les droits, relever l'état de visionnage, reprendre.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::json;

use super::super::door_engine_tests::kit::Bench;
use super::super::door_local_tests::kit::kept;
use super::{phone, tell};
use crate::host::HttpMethod;
use crate::host::testing::json_response;
use crate::offline::engine::files::FileStore;

const TOY: &str = "a0000000000000000000000000000001";
const PULP: &str = "a0000000000000000000000000000002";
const VISIBILITY: &str = "/api/library/visibility";

/// Un serveur qui sait juger les titres gardés.
fn judging(hidden: &str) -> Bench {
    let bench = Bench::server();
    let http = &bench.host.http;
    http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"capabilities":["offline.verdicts"]}"#,
    );
    let verdict = json!({ "visible": [], "hidden": [hidden], "gone": [] });
    http.json(HttpMethod::Post, VISIBILITY, 200, &verdict.to_string());
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    tell(&bench, "ios", "wifi", false);
    bench.open(json!({}));
    bench.host.advance(1_000);
    bench.events();
    bench
}

#[test]
fn a_kept_title_is_judged_as_soon_as_it_has_arrived() {
    let bench = judging(PULP);
    kept(&bench, TOY, b"toy-story");
    bench.host.settle();
    let asked = bench.host.http.last().expect("une demande");
    assert!(asked.url.ends_with(VISIBILITY), "{}", asked.url);
    let file = bench.keep(super::super::door_engine_tests::kit::original(PULP, 4));
    let (_, request) = super::super::door_engine_tests::kit::transfer(&bench.events());
    bench.deliver(file, &request, b"pulp");
    bench.host.settle();
    assert_eq!(bench.state(PULP), json!(null), "caché par le serveur");
    assert_eq!(bench.state(TOY)["status"], "complete");
}

#[test]
fn the_app_can_ask_for_a_new_verdict_when_a_right_changes() {
    let bench = judging(PULP);
    kept(&bench, TOY, b"toy-story");
    bench.host.settle();
    let before = bench.host.http.count(HttpMethod::Post, VISIBILITY);
    bench.ask("refreshOfflineVerdicts", json!({}));
    assert_eq!(bench.host.http.count(HttpMethod::Post, VISIBILITY), before + 1);
}

/// Un serveur essoufflé cache dans le doute : ce qu'on a gardé revient de lui-même, sans autre geste.
#[test]
fn a_title_hidden_by_a_breathless_server_comes_back_on_its_own() {
    let bench = judging(PULP);
    kept(&bench, TOY, b"toy-story");
    bench.host.settle();
    let breathless = Rc::new(Cell::new(true));
    let read = breathless.clone();
    bench.host.http.handle(move |request| {
        let hidden = if read.get() { vec![TOY] } else { vec![] };
        let said = json!({ "visible": [], "hidden": hidden, "gone": [] });
        request
            .url
            .ends_with(VISIBILITY)
            .then(|| Ok(json_response(200, &said.to_string())))
    });
    bench.ask("refreshOfflineVerdicts", json!({}));
    assert_eq!(bench.state(TOY), json!(null), "dans le doute, caché");
    breathless.set(false);
    bench.host.advance(46_000);
    assert_eq!(bench.state(TOY)["status"], "complete");
}

/// L'app 1.40 gardait le jeton de reprise de l'iPhone dans la base : il passe à côté du `.part`.
#[test]
fn a_resume_token_of_before_moves_next_to_its_part() {
    let bench = phone("ios", "wifi", json!({}));
    let key = "resume-token:media/film/original-ms1.mkv.part";
    bench.ask("settingSet", json!({ "key": key, "value": "amV0b24=" }));
    // Rouvrir à l'identique refait ce qui se fait à chaque ouverture.
    bench.open(json!({}));
    assert_eq!(
        bench
            .files
            .text("/racine/media/film/original-ms1.mkv.part.resume")
            .as_deref(),
        Some("jeton")
    );
    assert_eq!(bench.ask("settingGet", json!({ "key": key })), json!(null));
    assert!(!bench.files.exists("/racine/media/film/original-ms1.mkv.part"));
}

/// Le droit du compte, dit par le serveur, se retient ; en direct, Jellyfin seul décide.
#[test]
fn what_the_session_sees_follows_the_right_of_the_account() {
    let surface = |bench: &Bench| bench.ask("surface", json!({}));
    let refused = judging(PULP);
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

#[test]
fn each_title_of_the_device_is_said_once() {
    let bench = judging(PULP);
    kept(&bench, TOY, b"toy-story");
    let found = bench.ask("onDevice", json!({}));
    assert_eq!(found["items"], json!([{ "itemId": TOY, "state": "complete" }]));
}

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
    let before = bench.host.http.count(HttpMethod::Post, VISIBILITY);
    kept(&bench, TOY, b"toy-story");
    bench.host.settle();
    assert_eq!(bench.host.http.count(HttpMethod::Post, VISIBILITY), before + 1);
    let file = bench.keep(super::super::door_engine_tests::kit::original(PULP, 4));
    let (_, request) = super::super::door_engine_tests::kit::transfer(&bench.events());
    let before = bench.host.http.count(HttpMethod::Post, VISIBILITY);
    bench.deliver(file, &request, b"pulp");
    bench.host.settle();
    // Celui qui arrive juste derrière attend les suivants : une demande pour tous, pas une par titre.
    assert_eq!(bench.host.http.count(HttpMethod::Post, VISIBILITY), before);
    bench.host.advance(10_000);
    assert_eq!(bench.host.http.count(HttpMethod::Post, VISIBILITY), before + 1);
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

/// Chaque sonde réveille le modem : pendant un film gardé, aucune ne part toute seule ; à la fin, une part aussitôt.
#[test]
fn a_kept_film_silences_the_periodic_probe_of_a_phone_only() {
    let watched = |bench: &Bench| {
        let probes = || bench.host.http.count(HttpMethod::Get, "/api/health");
        bench
            .host
            .ask(json!({ "domain": "connectivity", "type": "start", "onlineIntervalMs": 90_000, "onlineFull": true }));
        bench.host.advance(2_000);
        kept(bench, TOY, b"toy-story");
        // Les relectures de l'ouverture, sans réponse ici, s'épuisent d'abord : une requête en échec sonde toujours.
        bench.host.advance(120_000);
        bench.ask("setNowPlaying", json!({ "itemId": TOY }));
        let before = probes();
        bench.host.advance(900_000);
        let during = probes() - before;
        bench.ask("clearNowPlaying", json!({ "itemId": TOY }));
        bench.host.settle();
        (during, probes() - before - during)
    };
    assert_eq!(watched(&phone("ios", "wifi", json!({}))), (0, 1));
    // Un ordinateur sonde comme avant, film ou pas.
    let desktop = Bench::server();
    desktop
        .host
        .http
        .json(HttpMethod::Get, "/api/health", 200, r#"{"status":"ok"}"#);
    desktop.host.http.json(
        HttpMethod::Get,
        "/api/jellyfin/System/Info/Public",
        200,
        r#"{"Id":"jf"}"#,
    );
    desktop.open(json!({}));
    let (during, after) = watched(&desktop);
    assert!(during >= 9, "{during}");
    assert_eq!(after, 0);
}

/// Un film Allégé d'avant, sans image sur l'iPhone : quatre octets se récrivent à l'ouverture, une fois pour toutes.
#[test]
fn a_light_film_of_before_gets_its_picture_back_on_an_iphone() {
    const FILM: &str = "/racine/media/film/light-ms1-p720.mp4";
    let reopened = |system: &str| {
        let bench = phone(system, "wifi", json!({}));
        // Une installation neuve n'a rien à réparer : la passe est faite. Celle d'avant ne l'avait pas.
        bench.host.advance(1_000);
        bench.ask("settingRemove", json!({ "key": "hevc_tag_repair" }));
        let (_, request) = {
            bench.keep(super::super::door_engine_tests::kit::light("film"));
            bench.host.settle();
            let events = bench.events();
            if system == "android" {
                bench.host.puller.finish(0, crate::host::PullEnd::Canceled);
                return bench;
            }
            super::super::door_engine_tests::kit::transfer(&events)
        };
        let old = crate::offline::engine::light_index::tests::whole(true);
        bench.deliver(1, &request, &old);
        bench.files.write_bytes(FILM, &old).expect("tel qu'il était arrivé");
        bench.open(json!({}));
        bench.host.advance(1_000);
        bench
    };
    let bench = reopened("ios");
    assert_eq!(bench.state("film")["status"], "complete");
    assert!(bench.files.text(FILM).is_some_and(|film| film.contains("hvc1")));
    assert_eq!(bench.ask("settingGet", json!({ "key": "hevc_tag_repair" })), "1");
    // Android lit les deux formes : rien à y faire.
    assert_eq!(
        reopened("android").ask("settingGet", json!({ "key": "hevc_tag_repair" })),
        json!(null)
    );
}

#[test]
fn each_title_of_the_device_is_said_once() {
    let bench = judging(PULP);
    kept(&bench, TOY, b"toy-story");
    let found = bench.ask("onDevice", json!({}));
    assert_eq!(found["items"], json!([{ "itemId": TOY, "state": "complete" }]));
}

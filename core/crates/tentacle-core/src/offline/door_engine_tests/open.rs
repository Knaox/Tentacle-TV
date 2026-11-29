//! Ouvrir le moteur : refusé avant, au nom de la session ensuite — et son
//! fournisseur vient de la session du cœur, jamais du client.

use serde_json::json;

use super::kit::{Bench, light, open_fields, original, transfer};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_TOKEN, TestHost};

#[test]
fn an_engine_intent_before_the_opening_is_refused() {
    let bench = Bench::direct();
    let refused = json!({ "status": "refused", "code": "offline_closed" });
    let intents = [
        ("list", json!({})),
        ("engineStatus", json!({})),
        ("engineLimits", json!({ "limits": {} })),
        ("engineRefreshProvider", json!({})),
        ("sweepRetries", json!({})),
        ("enqueue", json!({ "items": [original("film", 4)], "freeBytes": 1 })),
        ("pause", json!({ "fileId": 1 })),
        ("diskUsage", json!({})),
        ("driverBytes", json!({ "fileId": 1, "bytes": 1 })),
        (
            "driverOutcome",
            json!({ "fileId": 1, "outcome": { "kind": "canceled" } }),
        ),
        ("finalized", json!({ "fileId": 1, "verdict": "ok" })),
    ];
    for (kind, fields) in intents {
        assert_eq!(bench.reply(kind, fields), refused, "{kind}");
    }
    assert!(bench.events().is_empty());
    // Fermer un moteur fermé ne refuse rien.
    assert_eq!(bench.reply("engineClose", json!({}))["status"], "ok");
}

#[test]
fn without_a_session_the_engine_does_not_open() {
    let bench = Bench::on(TestHost::new());
    let reply = bench.reply("engineOpen", open_fields(json!({})));
    assert_eq!(reply, json!({ "status": "refused", "code": "no_session" }));
    assert_eq!(bench.reply("list", json!({}))["code"], "offline_closed");
}

#[test]
fn the_provider_comes_from_the_session_direct_or_server() {
    let direct = Bench::direct();
    let status = direct.open(json!({}));
    assert_eq!(status["source"], "jellyfin");
    assert_eq!(status["started"], true);
    assert_eq!(status["serverPrepares"], false);
    assert_eq!(status["pending"], 0);
    assert_eq!(status["nextWakeAt"], json!(null));
    // Le démarrage s'annonce : l'interface relit ses listes.
    assert_eq!(direct.events(), [json!({ "domain": "offline", "type": "changed" })]);

    let server = Bench::server();
    let status = server.open(json!({}));
    assert_eq!(status["source"], "tentacle");
    assert_eq!(status["started"], true);
    // Le serveur de ce test n'a rien déclaré : pas de préparation.
    assert_eq!(status["serverPrepares"], false);
    // Ce que l'état dit du moteur ne porte ni jeton ni adresse.
    let text = status.to_string();
    assert!(!text.contains(TEST_TOKEN) && !text.contains("tentacle.test"), "{text}");
}

#[test]
fn reopening_the_same_place_is_harmless_and_another_place_needs_a_close() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 4));
    let (_, request) = transfer(&bench.events());
    // Un rechargement de l'app rouvre à l'identique : le transfert en vol n'est pas relancé.
    let status = bench.open(json!({ "parallel": 1 }));
    assert_eq!(status["pending"], 1);
    assert!(super::kit::of_type(&bench.events(), "transfer").is_empty());
    let elsewhere = json!({ "dbPath": ":memory:", "mediaRoot": "/ailleurs" });
    assert_eq!(
        bench.reply("engineOpen", elsewhere.clone())["code"],
        "offline_already_open"
    );
    // Fermer arrête ce qui est en vol, comme une suspension du système…
    bench.ask("engineClose", json!({}));
    let closing = bench.events();
    assert_eq!(
        closing[0],
        json!({ "domain": "offline", "type": "signal", "fileId": file, "flags": { "pause": true, "cancel": false } })
    );
    // …et le rapport du pilote qui suit n'a plus personne à qui parler.
    bench.write(&request, b"fi");
    let late = bench.reply(
        "driverOutcome",
        json!({ "fileId": file, "outcome": { "kind": "paused", "bytesKnown": 2 } }),
    );
    assert_eq!(late["code"], "offline_closed");
    assert_eq!(bench.reply("engineOpen", elsewhere)["status"], "ok");
    assert_eq!(bench.host.alive_tasks(), 0, "aucune tâche de fond ne survit à rien");
}

#[test]
fn a_server_that_prepares_serves_the_light_file_with_the_tag_of_this_device() {
    let bench = Bench::server();
    bench.host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"capabilities":["offline.serverPrepare"]}"#,
    );
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let status = bench.open(json!({}));
    assert_eq!(status["serverPrepares"], true);
    bench.keep(light("film"));
    let (_, request) = transfer(&bench.events());
    let url = request["url"].as_str().expect("une adresse");
    let (route, tag) = url.split_once("&tag=").expect("l'étiquette de l'appareil");
    assert_eq!(
        route,
        "https://tentacle.test/api/downloads/prepared/film?mediaSourceId=ms1&preset=p720"
    );
    // Née au hasard, une fois : `m` puis 23 lettres ou chiffres.
    assert_eq!(tag.len(), 24);
    assert!(
        tag.starts_with('m')
            && tag
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    );
    assert!(!url.contains(TEST_TOKEN), "le jeton ne va jamais dans l'adresse");
    assert_eq!(request["headers"]["Authorization"], format!("Bearer {TEST_TOKEN}"));
    // Une préparation se reprend par plage : rien n'est oublié au départ.
    assert_eq!(request["forgetResumeState"], false);
}

#[test]
fn the_start_waits_for_what_the_server_declares() {
    let bench = Bench::server();
    bench.host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"capabilities":["offline.serverPrepare"]}"#,
    );
    // La session vient de changer : le serveur n'a pas encore dit ce qu'il sait faire.
    crate::capabilities::session_changed(&bench.host.context());
    let status = bench.ask_before_background("engineOpen", open_fields(json!({})));
    assert_eq!((&status["started"], &status["source"]), (&json!(false), &json!(null)));
    // Un titre gardé en attendant entre en file, et ne part pas : démarrer
    // maintenant le ferait transcoder en direct au lieu d'être préparé.
    let outcome = bench.ask_before_background(
        "enqueue",
        json!({ "items": [light("film")], "freeBytes": super::kit::FREE }),
    );
    assert_eq!(outcome["accepted"], true);
    assert!(super::kit::of_type(&bench.events(), "transfer").is_empty());
    // Le serveur répond : le moteur démarre de lui-même, par la préparation.
    bench.host.settle();
    let (_, request) = transfer(&bench.events());
    assert!(
        request["url"]
            .as_str()
            .is_some_and(|url| url.contains("/api/downloads/prepared/film?"))
    );
    let status = bench.ask("engineStatus", json!({}));
    assert_eq!(
        (&status["started"], &status["serverPrepares"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(bench.host.alive_tasks(), 0);
}

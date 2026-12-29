//! « Wi-Fi seulement », « Continuer en données mobiles », « Continuer en arrière-plan », et l'app derrière.

use serde_json::json;

use super::super::door_engine_tests::kit::{of_type, original, transfer};
use super::{phone, tell};

#[test]
fn mobile_data_starts_nothing_until_accepted_and_the_wifi_forgets_it() {
    let bench = phone("ios", "cellular", json!({}));
    bench.keep(original("film", 4));
    assert!(
        of_type(&bench.events(), "transfer").is_empty(),
        "« Wi-Fi seulement » est le défaut"
    );
    let settings = bench.ask("transferSettings", json!({}));
    assert_eq!(
        settings,
        json!({ "wifiOnly": true, "background": true, "cellularAccepted": false, "waits": "wifi" })
    );
    let page = bench.ask("deviceView", json!({ "freeBytes": 1_000 }));
    assert_eq!(page["queue"]["rows"][0]["state"], "waitsForWifi", "{page}");
    assert_eq!(page["queue"]["waits"], "wifi");

    bench.ask("acceptCellular", json!({ "on": true }));
    transfer(&bench.events());
    assert_eq!(bench.ask("transferSettings", json!({}))["waits"], json!(null));

    // Le Wi-Fi revenu oublie l'accord : les données mobiles redemandent, et ce qui volait s'arrête.
    tell(&bench, "ios", "wifi", false);
    bench.events();
    tell(&bench, "ios", "cellular", false);
    assert_eq!(bench.ask("transferSettings", json!({}))["cellularAccepted"], false);
    assert_eq!(of_type(&bench.events(), "signal")[0]["flags"]["pause"], true);
}

#[test]
fn turning_wifi_only_off_lets_the_queue_go_at_once() {
    let bench = phone("ios", "cellular", json!({}));
    bench.keep(original("film", 4));
    bench.events();
    let settings = bench.ask("setTransferSettings", json!({ "wifiOnly": false }));
    assert_eq!(
        (&settings["wifiOnly"], &settings["waits"]),
        (&json!(false), &json!(null))
    );
    transfer(&bench.events());
    // Le réglage est dans la base, sous la clé des téléphones d'aujourd'hui.
    assert_eq!(bench.ask("settingGet", json!({ "key": "wifi_only" })), "0");
}

/// Une tâche remise à iOS continue l'app endormie : elle porte elle-même « Wi-Fi seulement », et en change en route.
#[test]
fn the_rule_goes_with_the_task_and_follows_the_setting() {
    let bench = phone("ios", "wifi", json!({}));
    let file = bench.keep(original("film", 4));
    let (_, request) = transfer(&bench.events());
    assert_eq!(request["cellular"], false, "« Wi-Fi seulement » est le défaut");

    bench.ask("setTransferSettings", json!({ "wifiOnly": false }));
    let events = bench.events();
    let changed = of_type(&events, "cellular");
    assert_eq!(changed.len(), 1);
    assert_eq!(
        (&changed[0]["fileId"], &changed[0]["allowed"]),
        (&json!(file), &json!(true))
    );
    assert!(of_type(&events, "signal").is_empty(), "rien ne se met en pause");
    assert!(of_type(&events, "transfer").is_empty(), "rien ne se redemande");
    assert_eq!(bench.state("film")["status"], "downloading");

    bench.ask("setTransferSettings", json!({ "wifiOnly": true }));
    assert_eq!(of_type(&bench.events(), "cellular")[0]["allowed"], false);
    // Un autre réglage, l'app derrière : la règle n'a pas bougé, la tâche non plus.
    tell(&bench, "ios", "wifi", true);
    assert!(of_type(&bench.events(), "cellular").is_empty());
}

/// Sur Android, le moteur tire lui-même et reste éveillé : personne n'a rien à remettre.
#[test]
fn a_puller_has_no_task_to_hand_back() {
    let bench = phone("android", "wifi", json!({}));
    bench.keep(original("film", 4));
    bench.host.settle();
    bench.ask("setTransferSettings", json!({ "wifiOnly": false }));
    assert!(of_type(&bench.events(), "cellular").is_empty());
}

/// iOS suspend l'app : elle remet trois titres au système avant de s'endormir.
#[test]
fn an_iphone_going_behind_hands_three_titles_over() {
    let bench = phone("ios", "wifi", json!({}));
    for item in ["un", "deux", "trois", "quatre"] {
        bench.keep(original(item, 4));
    }
    assert_eq!(
        of_type(&bench.events(), "transfer").len(),
        1,
        "un seul tant que l'app est là"
    );
    tell(&bench, "ios", "wifi", true);
    assert_eq!(of_type(&bench.events(), "transfer").len(), 2);
    // Android garde l'app vivante : son rythme ne change pas.
    let bench = phone("android", "wifi", json!({}));
    for item in ["un", "deux"] {
        bench.keep(original(item, 4));
    }
    tell(&bench, "android", "wifi", true);
    bench.host.settle();
    assert_eq!(bench.host.puller.asked().len(), 1);
}

#[test]
fn without_background_transfers_what_flies_stops_behind_and_comes_back_in_front() {
    let bench = phone("ios", "wifi", json!({}));
    bench.ask("setTransferSettings", json!({ "background": false }));
    let file = bench.keep(original("film", 4));
    bench.events();
    tell(&bench, "ios", "wifi", true);
    assert_eq!(of_type(&bench.events(), "signal")[0]["flags"]["pause"], true);
    bench.outcome(file, json!({ "kind": "paused", "bytesKnown": 2 }));
    assert_eq!(
        bench.state("film")["pausedByUser"],
        false,
        "une pause du système, pas la sienne"
    );
    tell(&bench, "ios", "wifi", false);
    transfer(&bench.events());
}

/// Le bureau ne dit rien de lui : il garde les réglages qu'il a donnés.
#[test]
fn a_computer_that_says_nothing_keeps_its_own_limits() {
    let bench = super::Bench::server();
    bench.open(json!({ "parallel": 2 }));
    bench.events();
    for item in ["un", "deux", "trois"] {
        bench.keep(original(item, 4));
    }
    assert_eq!(of_type(&bench.events(), "transfer").len(), 2);
    let settings = bench.ask("transferSettings", json!({}));
    assert_eq!(settings["waits"], json!(null));
}

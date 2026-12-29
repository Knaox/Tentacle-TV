//! Le suivi d'un lot hors de l'app, JavaScript endormi : ce que le moteur dit au natif, et quand il se tait.

use serde_json::{Value, json};

use super::super::door_engine_tests::kit::{Bench, of_type, original, transfer};
use super::{phone, tell};
use crate::offline::shelf::follow::tests::words;

fn set_up(bench: &Bench, live: bool, notify_ready: bool) {
    let setup = json!({ "lang": "fr", "words": words(), "live": live, "notifyReady": notify_ready });
    bench.ask("followTransfers", json!({ "setup": setup }));
}

/// Un téléphone qui a donné ses mots avant d'ouvrir le hors ligne, comme l'app le fait.
fn followed(system: &str, live: bool) -> Bench {
    let bench = phone(system, "wifi", json!({}));
    set_up(&bench, live, true);
    bench.host.settle();
    bench.events();
    bench
}

/// Les dessins de ces évènements : la carte de chacun.
fn cards(events: &[Value]) -> Vec<Value> {
    of_type(events, "live")
        .iter()
        .map(|event| event["card"].clone())
        .collect()
}

fn last_card(events: &[Value]) -> Value {
    cards(events).last().cloned().expect("un dessin")
}

fn fate(bench: &Bench, drawing: &Value, fate: &str) {
    bench.ask("liveFate", json!({ "drawing": drawing, "fate": fate }));
}

#[test]
fn a_lot_is_drawn_measured_and_wiped_without_any_screen() {
    let bench = followed("ios", true);
    const MB: i64 = 1_000_000;
    let file = bench.keep(original("film", 100 * MB));
    bench.host.settle();
    let events = bench.events();
    let (_, request) = transfer(&events);
    let first = last_card(&events);
    assert_eq!(first["headline"], "film");
    assert_eq!(
        (&first["status"], &first["holds"]),
        (&json!("Calcul du temps restant…"), &json!(true))
    );
    assert_eq!(first["deepLink"], "tentacle://on-device?item=film");
    assert_eq!(of_type(&events, "notice")[0]["notice"]["kind"], "askPermission");

    // Dix mégaoctets toutes les dix secondes : le temps restant se mesure, et se dit.
    for step in 1..=3 {
        bench.host.advance(2_500);
        bench.ask("driverBytes", json!({ "fileId": file, "bytes": step * 5 * MB }));
    }
    let measured = last_card(&bench.events());
    assert_eq!(measured["phase"], "transferring");
    assert_eq!(measured["holds"], false);
    assert!(
        measured["status"]
            .as_str()
            .is_some_and(|said| said.starts_with("Prêt dans"))
    );
    assert!(measured["endsAtMs"].is_number() && measured["barStartMs"].is_number());

    // Rien de neuf : le natif n'est pas dérangé.
    bench.ask("driverBytes", json!({ "fileId": file, "bytes": 15 * MB + 1 }));
    assert!(cards(&bench.events()).is_empty());

    bench.host.advance(1_000);
    let ended = bench.deliver(file, &request, &vec![7; 100]);
    bench.host.settle();
    let ended = [ended, bench.events()].concat();
    // La taille ne correspond pas : le moteur le dit, et le lot continue. Livré en entier, tout s'efface.
    assert!(!of_type(&ended, "changed").is_empty());
}

#[test]
fn what_is_ready_is_announced_once_and_the_follow_goes() {
    let bench = followed("ios", true);
    let file = bench.keep(original("film", 4));
    bench.host.settle();
    let (_, request) = transfer(&bench.events());
    let ended = [bench.deliver(file, &request, b"film"), {
        bench.host.advance(1_000);
        bench.events()
    }]
    .concat();
    assert_eq!(last_card(&ended), json!(null), "plus rien n'attend");
    let notices = of_type(&ended, "notice");
    assert_eq!(notices.len(), 1);
    assert_eq!(
        notices[0]["notice"],
        json!({ "kind": "ready", "title": "Prêt à regarder hors ligne", "body": "« film » est sur votre appareil.", "itemId": "film" })
    );
    bench.host.advance(60_000);
    assert!(cards(&bench.events()).is_empty(), "effacé une fois");
}

/// iOS ne laisse démarrer une activité que l'app devant ; balayée par la personne, elle ne revient pas dans ce lot.
#[test]
fn a_refused_drawing_comes_back_in_front_and_a_dismissed_one_does_not() {
    let bench = followed("ios", true);
    let file = bench.keep(original("film", 4));
    bench.host.settle();
    let drawing = of_type(&bench.events(), "live").last().expect("un dessin")["drawing"].clone();
    fate(&bench, &drawing, "refused");
    bench.events();
    tell(&bench, "ios", "wifi", true);
    let behind = bench.events();
    assert_eq!(cards(&behind).len(), 1, "l'état du moment, avant de s'endormir");
    fate(&bench, &of_type(&behind, "live")[0]["drawing"], "refused");
    // Un sort qui arrive tard ne compte pas.
    fate(&bench, &drawing, "dismissed");
    tell(&bench, "ios", "wifi", false);
    let front = bench.events();
    assert_eq!(cards(&front).len(), 1, "de retour devant, il se repose");
    fate(&bench, &of_type(&front, "live")[0]["drawing"], "dismissed");
    tell(&bench, "ios", "wifi", true);
    tell(&bench, "ios", "wifi", false);
    bench.ask("pause", json!({ "fileId": file }));
    bench.host.advance(20_000);
    assert!(cards(&bench.events()).is_empty(), "elle n'en veut pas");
    // Le lot s'en va : les siennes s'effacent, le prochain aura la sienne.
    bench.ask("cancel", json!({ "fileId": file }));
    bench.outcome(file, json!({ "kind": "canceled" }));
    bench.host.advance(1_000);
    bench.keep(original("autre", 4));
    bench.host.advance(1_000);
    assert_eq!(last_card(&bench.events())["headline"], "autre");
}

/// Le suivi coupé, iOS ne montre rien ; Android garde la notification que son service exige, prête avant lui.
#[test]
fn without_the_live_follow_android_keeps_a_plain_notice_as_long_as_the_app_is_held() {
    let bench = followed("ios", false);
    bench.keep(original("film", 4));
    bench.host.settle();
    assert!(cards(&bench.events()).is_empty());

    let bench = followed("android", false);
    let file = bench.keep(original("film", 4));
    bench.host.settle();
    let events = bench.events();
    let kinds: Vec<&str> = events
        .iter()
        .filter_map(|event| event["type"].as_str())
        .filter(|kind| ["live", "held"].contains(kind))
        .collect();
    assert_eq!(kinds, ["live", "held"], "{events:?}");
    let plain = last_card(&events);
    assert_eq!(
        (&plain["headline"], &plain["status"], &plain["deepLink"]),
        (
            &json!("Transferts en cours"),
            &json!("1 titre en préparation"),
            &json!(null)
        )
    );
    assert_eq!(of_type(&events, "held")[0]["keepsApp"], true);
    // En attente du Wi-Fi, plus rien ne tient l'app : elle s'efface avec le service.
    tell(&bench, "android", "cellular", false);
    bench.host.advance(1_000);
    let events = bench.events();
    assert_eq!(of_type(&events, "held")[0]["keepsApp"], false);
    assert_eq!(last_card(&events), json!(null));
    bench.ask("cancel", json!({ "fileId": file }));

    // Le suivi rallumé en pleine attente la dit : « En attente du Wi-Fi ».
    bench.keep(original("autre", 4));
    bench.host.advance(1_000);
    bench.events();
    set_up(&bench, true, true);
    assert_eq!(last_card(&bench.events())["status"], "En attente du Wi-Fi");
}

/// Un ordinateur, ou une app qui n'a pas encore donné ses mots : rien ne se dit.
#[test]
fn nobody_who_did_not_ask_hears_about_it() {
    let desktop = Bench::server();
    set_up(&desktop, true, true);
    desktop.open(json!({}));
    desktop.keep(original("film", 4));
    desktop.host.advance(5_000);
    let events = desktop.events();
    assert!(of_type(&events, "live").is_empty() && of_type(&events, "notice").is_empty());
    let silent = phone("ios", "wifi", json!({}));
    silent.keep(original("film", 4));
    silent.host.advance(5_000);
    assert!(of_type(&silent.events(), "live").is_empty());
}

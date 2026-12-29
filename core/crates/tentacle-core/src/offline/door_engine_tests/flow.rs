//! De la mise en file au titre gardé, et la coupure réseau qui se relance
//! SEULE quand le temps avance — par la porte, face au serveur Tentacle.

use serde_json::json;

use super::kit::{Bench, cut, of_type, original, transfer, types};
use crate::host::testing::TEST_TOKEN;
use crate::offline::engine::files::FileStore;

const FINAL: &str = "/racine/media/film/original-ms1.mkv";

#[test]
fn a_kept_title_goes_from_the_queue_to_the_device() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    let file = bench.keep(original("film", 4));
    let events = bench.events();
    // La liste à relire, la demande pour le pilote natif, puis l'activité.
    assert_eq!(types(&events), ["changed", "transfer", "busy", "held"]);
    let expected = json!({
        "domain": "offline", "type": "transfer", "fileId": file,
        "request": {
            "url": "https://tentacle.test/api/downloads/original/film?mediaSourceId=ms1",
            "headers": { "Authorization": format!("Bearer {TEST_TOKEN}") },
            "partPath": format!("{FINAL}.part"), "resumeFrom": 0, "forgetResumeState": false, "cellular": true,
        },
    });
    assert_eq!(events[1], expected);
    assert_eq!(events[2]["busy"], true);
    assert_eq!(
        events[3],
        json!({ "domain": "offline", "type": "held", "transferring": true, "awaitingRetry": false, "awaitingServer": false, "keepsApp": true })
    );
    assert_eq!(bench.state("film")["status"], "downloading");
    assert_eq!(bench.ask("engineStatus", json!({}))["pending"], 1);

    // Le pilote rapporte : en-têtes, total, octets (la progression est étranglée à 700 ms).
    let (_, request) = transfer(&events);
    bench.ask("driverHeaders", json!({ "fileId": file, "status": 200 }));
    bench.ask("driverTotal", json!({ "fileId": file, "totalBytes": 4 }));
    bench.ask("driverBytes", json!({ "fileId": file, "bytes": 1 }));
    assert!(bench.events().is_empty(), "rien à dire avant 700 ms");
    bench.host.advance(1_000);
    bench.write(&request, b"fi");
    bench.ask("driverBytes", json!({ "fileId": file, "bytes": 2 }));
    assert_eq!(
        bench.events(),
        [json!({ "domain": "offline", "type": "progress", "fileId": file, "bytesDone": 2, "expectedSize": 4 })]
    );

    // La fin : `changed`, plus rien en cours, et le titre est `complete` dans la liste.
    let done = bench.deliver(file, &request, b"film");
    assert_eq!(types(&done), ["changed", "busy", "held"]);
    assert_eq!(done[1]["busy"], false);
    let list = bench.ask("list", json!({}));
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    let entry = &list[0];
    assert_eq!(
        (&entry["status"], &entry["bytesDone"], &entry["itemId"], &entry["title"]),
        (&json!("complete"), &json!(4), &json!("film"), &json!("film"))
    );
    assert_eq!(bench.files.text(FINAL).as_deref(), Some("film"));
    assert!(!bench.files.exists(&format!("{FINAL}.part")));
    assert_eq!(bench.ask("engineStatus", json!({}))["pending"], 0);
    assert_eq!(bench.ask("diskUsage", json!({})), 4);
}

#[test]
fn a_network_cut_restarts_alone_when_time_passes() {
    let bench = Bench::server();
    let idle = bench.host.alive_tasks();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());
    bench.write(&request, b"film");
    let cut_at = bench.host.now_ms();
    let after = bench.outcome(file, cut(4));
    // Une coupure est une pause SYSTÈME datée, pas une erreur — et rien ne repart tout de suite.
    assert!(of_type(&after, "transfer").is_empty());
    let held = of_type(&after, "held");
    assert_eq!(
        (&held[0]["transferring"], &held[0]["awaitingRetry"]),
        (&json!(false), &json!(true))
    );
    let paused = bench.state("film");
    assert_eq!(
        (
            &paused["status"],
            &paused["errorCode"],
            &paused["bytesDone"],
            &paused["pausedByUser"]
        ),
        (&json!("paused"), &json!(null), &json!(4), &json!(false))
    );
    assert_eq!(paused["nextRetryAt"], cut_at + 5_000);
    let status = bench.ask("engineStatus", json!({}));
    assert_eq!(
        (&status["nextWakeAt"], &status["pending"]),
        (&json!(cut_at + 5_000), &json!(1))
    );
    assert_eq!(bench.host.alive_tasks(), idle + 1, "un seul réveil attend");

    // Avant l'échéance : rien, même si l'hôte balaie (retour au premier plan).
    bench.host.advance(4_999);
    bench.ask("sweepRetries", json!({}));
    assert!(bench.events().is_empty());
    // À l'échéance : le cœur se réveille SEUL, et le transfert reprend à l'octet où il en était.
    bench.host.advance(1);
    let (again, resumed) = transfer(&bench.events());
    assert_eq!(again, file);
    assert_eq!((&resumed["resumeFrom"], &resumed["url"]), (&json!(4), &request["url"]));
    assert_eq!(bench.host.alive_tasks(), idle, "le réveil a sonné : plus rien n'attend");
    bench.write(&resumed, b"film");
    bench.outcome(file, json!({ "kind": "done", "status": 206 }));
    let row = bench.state("film");
    assert_eq!(
        (&row["status"], &row["bytesDone"], &row["nextRetryAt"]),
        (&json!("complete"), &json!(8), &json!(null))
    );
    assert_eq!(
        bench.files.text("/racine/media/film/original-ms1.mkv").as_deref(),
        Some("filmfilm")
    );
}

#[test]
fn a_closer_deadline_replaces_the_wake_and_each_file_restarts_at_its_hour() {
    let bench = Bench::server();
    let idle = bench.host.alive_tasks();
    bench.open(json!({ "parallel": 2 }));
    let first = bench.keep(original("un", 4));
    let second = bench.keep(original("deux", 4));
    assert_eq!(of_type(&bench.events(), "transfer").len(), 2);
    let started = bench.host.now_ms();
    let wake_at = || bench.ask("engineStatus", json!({}))["nextWakeAt"].clone();

    // Le premier est coupé : relance dans 5 s. Relancé, coupé encore sans un octet : 15 s de plus.
    bench.outcome(first, cut(0));
    bench.host.advance(5_000);
    assert_eq!(transfer(&bench.events()).0, first);
    bench.outcome(first, cut(0));
    assert_eq!(wake_at(), started + 20_000);
    // Le second est coupé une seconde plus tard : sa relance (5 s) tombe AVANT.
    bench.host.advance(1_000);
    bench.outcome(second, cut(0));
    assert_eq!(wake_at(), started + 11_000);
    assert_eq!(bench.host.alive_tasks(), idle + 1, "l'ancien réveil est arrêté");

    bench.host.advance(4_999);
    assert!(of_type(&bench.events(), "transfer").is_empty());
    bench.host.advance(1);
    assert_eq!(transfer(&bench.events()).0, second);
    assert_eq!(wake_at(), started + 20_000);
    bench.host.advance(8_999);
    assert!(of_type(&bench.events(), "transfer").is_empty());
    bench.host.advance(1);
    assert_eq!(transfer(&bench.events()).0, first);
    assert_eq!(wake_at(), json!(null));
    assert_eq!(bench.host.alive_tasks(), idle);
}

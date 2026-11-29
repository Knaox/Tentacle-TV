//! Retirer un titre gardé, par la porte : le fichier et sa fiche partent —
//! jamais sous un transfert qui écrit encore.

use serde_json::json;

use super::kit::{Bench, original, transfer, types};
use crate::offline::engine::files::FileStore;

const FINAL: &str = "/racine/media/film/original-ms1.mkv";

#[test]
fn removing_a_kept_title_takes_the_file_and_the_record_with_it() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 4));
    let (_, request) = transfer(&bench.events());
    bench.deliver(file, &request, b"film");
    assert!(bench.files.exists(FINAL));
    let removed = bench.ask("remove", json!({ "fileId": file }));
    assert_eq!(removed, json!({ "fileDeleted": true, "metaDeleted": true }));
    assert_eq!(types(&bench.events()), ["changed"]);
    assert_eq!(bench.ask("list", json!({})), json!([]));
    assert!(!bench.files.exists(FINAL));
    assert_eq!(bench.ask("diskUsage", json!({})), 0);
    // Retirer ce qui n'est plus là ne casse rien.
    let again = bench.ask("remove", json!({ "fileId": file }));
    assert_eq!(again, json!({ "fileDeleted": false, "metaDeleted": false }));
}

#[test]
fn a_transfer_in_flight_is_canceled_and_the_driver_awaited_before_the_removal() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let next = bench.keep(original("suite", 4));
    let (_, request) = transfer(&bench.events());
    bench.write(&request, b"fi");

    // Le retrait ANNULE d'abord : le pilote reçoit la bascule, et la réponse attend son rapport.
    let reply = bench.ask_later("remove", json!({ "fileId": file }));
    let expected = json!({
        "domain": "offline", "type": "signal", "fileId": file, "flags": { "pause": false, "cancel": true },
    });
    assert_eq!(bench.events(), [expected]);
    assert!(reply.borrow().is_none(), "rien n'est retiré sous un pilote qui écrit");
    assert_eq!(bench.state("film")["status"], "canceled");

    // Le pilote s'arrête : sa place va au suivant, puis le titre est retiré.
    let ended = bench.outcome(file, json!({ "kind": "canceled" }));
    assert_eq!(transfer(&ended).0, next);
    bench.host.advance(50);
    let answer = reply.borrow().clone().expect("la réponse est arrivée");
    assert_eq!(answer["data"], json!({ "fileDeleted": true, "metaDeleted": true }));
    let list = bench.ask("list", json!({}));
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    assert_eq!(list[0]["itemId"], "suite");
    assert!(!bench.files.exists(&format!("{FINAL}.part")));
}

#[test]
fn a_driver_that_never_stops_keeps_the_title_and_the_removal_is_refused() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    bench.events();
    let started = bench.host.elapsed_ms();
    let reply = bench.reply("remove", json!({ "fileId": file }));
    assert_eq!(
        reply,
        json!({ "status": "refused", "code": "offline_transfer_running" })
    );
    assert_eq!(bench.host.elapsed_ms() - started, 5_000, "le pilote a eu cinq secondes");
    // L'annulation est écrite, le titre est toujours là : le retrait se redemandera.
    assert_eq!(bench.state("film")["status"], "canceled");
    assert_eq!(bench.ask("engineStatus", json!({}))["pending"], 1);
}

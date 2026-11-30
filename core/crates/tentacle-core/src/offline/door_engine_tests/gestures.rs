//! Les gestes par la porte : pause, reprise, annulation, suspension du
//! système, réglages de la plateforme, lot refusé, et les lectures de la base.

use serde_json::json;

use super::kit::{Bench, of_type, original, transfer, types};
use crate::offline::engine::files::FileStore;

const FINAL: &str = "/racine/media/film/original-ms1.mkv";

fn signal(file_id: i64, pause: bool, cancel: bool) -> serde_json::Value {
    json!({ "domain": "offline", "type": "signal", "fileId": file_id, "flags": { "pause": pause, "cancel": cancel } })
}

#[test]
fn a_transfer_in_flight_is_paused_resumed_then_canceled() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());

    // Pause : le pilote reçoit la bascule, s'arrête, et le dit.
    bench.ask("pause", json!({ "fileId": file }));
    assert_eq!(
        bench.events(),
        [
            signal(file, true, false),
            json!({ "domain": "offline", "type": "changed" })
        ]
    );
    bench.write(&request, b"fil");
    let stopped = bench.outcome(file, json!({ "kind": "paused", "bytesKnown": 3 }));
    assert_eq!(types(&stopped), ["changed", "busy", "held"]);
    let paused = bench.state("film");
    assert_eq!(
        (
            &paused["status"],
            &paused["pausedByUser"],
            &paused["bytesDone"],
            &paused["nextRetryAt"]
        ),
        (&json!("paused"), &json!(true), &json!(3), &json!(null))
    );
    // Une pause EXPLICITE ne se relève ni avec le temps, ni au retour du réseau.
    bench.host.advance(120_000);
    bench.ask("resumeSystemPauses", json!({}));
    assert!(of_type(&bench.events(), "transfer").is_empty());

    // Reprise : à l'octet où il en était.
    bench.ask("resume", json!({ "fileId": file }));
    let (again, resumed) = transfer(&bench.events());
    assert_eq!((again, &resumed["resumeFrom"]), (file, &json!(3)));

    // Annulation en vol : la bascule, l'intention écrite tout de suite, puis le `.part` part.
    bench.ask("cancel", json!({ "fileId": file }));
    assert_eq!(bench.events(), [signal(file, false, true)]);
    assert_eq!(bench.state("film")["status"], "canceled");
    let ended = bench.outcome(file, json!({ "kind": "canceled" }));
    assert_eq!(types(&ended), ["changed", "busy", "held"]);
    let row = bench.state("film");
    assert_eq!((&row["status"], &row["bytesDone"]), (&json!("canceled"), &json!(0)));
    assert!(!bench.files.exists(&format!("{FINAL}.part")));
    assert_eq!(bench.ask("engineStatus", json!({}))["pending"], 0);
}

#[test]
fn a_queued_file_is_paused_resumed_and_canceled_without_a_driver() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.keep(original("un", 4));
    let second = bench.keep(original("deux", 4));
    // Un seul transfert à la fois : le second attend sa place.
    assert_eq!(of_type(&bench.events(), "transfer").len(), 1);
    assert_eq!(bench.state("deux")["status"], "queued");
    bench.ask("pause", json!({ "fileId": second }));
    let paused = bench.state("deux");
    assert_eq!(
        (&paused["status"], &paused["pausedByUser"]),
        (&json!("paused"), &json!(true))
    );
    bench.ask("resume", json!({ "fileId": second }));
    assert_eq!(bench.state("deux")["status"], "queued");
    bench.events();
    bench.ask("cancel", json!({ "fileId": second }));
    // Rien n'était en vol : ni bascule, ni pilote — la liste est à relire, c'est tout.
    assert_eq!(types(&bench.events()), ["changed"]);
    assert_eq!(bench.state("deux")["status"], "canceled");
    assert_eq!(bench.ask("engineStatus", json!({}))["pending"], 1);
}

#[test]
fn a_system_suspension_stops_everything_and_the_return_of_the_conditions_restarts_it() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());
    bench.ask("suspendForSystem", json!({}));
    assert_eq!(bench.events()[0], signal(file, true, false));
    bench.write(&request, b"fi");
    bench.outcome(file, json!({ "kind": "paused", "bytesKnown": 2 }));
    let paused = bench.state("film");
    // Une pause SYSTÈME : pas celle de l'utilisateur, et aucune relance datée.
    assert_eq!(
        (&paused["status"], &paused["pausedByUser"], &paused["nextRetryAt"]),
        (&json!("paused"), &json!(false), &json!(null))
    );
    bench.host.advance(60_000);
    assert!(bench.events().is_empty());
    bench.ask("resumeSystemPauses", json!({}));
    let (again, resumed) = transfer(&bench.events());
    assert_eq!((again, &resumed["resumeFrom"]), (file, &json!(2)));
}

#[test]
fn nothing_starts_while_the_platform_forbids_transfers() {
    let bench = Bench::server();
    // Wi-Fi seulement, en données mobiles : la plateforme le dit dès l'ouverture.
    bench.open(json!({ "canTransfer": false }));
    bench.keep(original("film", 4));
    assert!(of_type(&bench.events(), "transfer").is_empty());
    let waiting = bench.state("film");
    assert_eq!(
        (&waiting["status"], &waiting["pausedByUser"]),
        (&json!("paused"), &json!(false))
    );
    // Le Wi-Fi revient : le réglage change, puis les pauses système repartent.
    let status = bench.ask("engineLimits", json!({ "limits": {} }));
    assert_eq!(status["started"], true);
    assert!(of_type(&bench.events(), "transfer").is_empty());
    bench.ask("resumeSystemPauses", json!({}));
    assert_eq!(of_type(&bench.events(), "transfer").len(), 1);
    // Deux places le temps d'une suspension : le suivant part à côté.
    bench.keep(original("suite", 4));
    assert!(of_type(&bench.events(), "transfer").is_empty());
    bench.ask("engineLimits", json!({ "limits": { "parallel": 2 } }));
    assert_eq!(of_type(&bench.events(), "transfer").len(), 1);
}

#[test]
fn a_batch_is_refused_as_a_whole_for_lack_of_space_or_for_an_unsafe_name() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    // L'espace libre est celui que le client mesure ; la marge par défaut est de 2 Gio.
    let tight = json!({ "items": [original("film", 4)], "freeBytes": 1_000 });
    let refused = bench.ask("enqueue", tight.clone());
    assert_eq!(
        refused,
        json!({ "accepted": false, "neededBytes": 4, "freeBytes": 1_000, "fileIds": [] })
    );
    assert!(bench.events().is_empty());
    assert_eq!(bench.ask("list", json!({})), json!([]));
    // Un téléphone garde une réserve plus petite.
    let mut phone = tight;
    phone["marginBytes"] = json!(0);
    assert_eq!(bench.ask("enqueue", phone)["accepted"], true);

    let unsafe_name = json!({ "items": [original("../ailleurs", 4)], "freeBytes": super::kit::FREE });
    assert_eq!(bench.reply("enqueue", unsafe_name)["code"], "invalid-item");
    let empty = json!({ "items": [], "freeBytes": super::kit::FREE });
    assert_eq!(bench.reply("enqueue", empty)["code"], "empty-batch");
}

#[test]
fn the_base_is_read_and_repaired_through_the_door() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 4));
    let (_, request) = transfer(&bench.events());
    bench.deliver(file, &request, b"film");
    assert_eq!(bench.ask("diskUsage", json!({})), 4);

    // « Supprimer après visionnage » : porté par le compte, et la liste est à relire.
    bench.ask(
        "setAutoDelete",
        json!({ "fileId": file, "enabled": true, "delayMinutes": 30 }),
    );
    assert_eq!(types(&bench.events()), ["changed"]);
    let entry = bench.state("film");
    assert_eq!(
        (&entry["autoDeleteAfterWatch"], &entry["autoDeleteDelayMinutes"]),
        (&json!(true), &json!(30))
    );

    // Le disque ne dit plus ce que dit la base : la réparation la recale, et l'annonce.
    bench.files.write_bytes(FINAL, b"filmxx").expect("écrit");
    bench
        .files
        .write_bytes("/racine/media/film/reste.finalizing", b"x")
        .expect("écrit");
    bench
        .files
        .write_bytes("/racine/media/film/inconnu.mkv", b"x")
        .expect("écrit");
    let report = bench.ask("repairUsage", json!({}));
    assert_eq!(report, json!({ "rebased": 1, "missing": 0, "removed": 1 }));
    assert_eq!(types(&bench.events()), ["changed"]);
    assert_eq!(bench.ask("diskUsage", json!({})), 6);
    // Ce qui n'a plus de propriétaire ne part que si la plateforme le demande.
    assert!(bench.files.exists("/racine/media/film/inconnu.mkv"));
    let swept = bench.ask("repairUsage", json!({ "removeOrphans": true }));
    assert_eq!(swept["removed"], 1);
    // Rien à réparer : rien à annoncer.
    bench.events();
    assert_eq!(
        bench.ask("repairUsage", json!({})),
        json!({ "rebased": 0, "missing": 0, "removed": 0 })
    );
    assert!(bench.events().is_empty());

    // Le média a disparu : le titre passe en défaut, comme la lecture locale le dirait.
    bench.files.remove(FINAL).expect("retiré");
    assert_eq!(bench.ask("repairUsage", json!({}))["missing"], 1);
    let gone = bench.state("film");
    assert_eq!(
        (&gone["status"], &gone["errorCode"]),
        (&json!("error"), &json!("missing"))
    );
}

#[test]
fn le_mode_hors_ligne_manuel_suspend_les_transferts_et_les_relance_a_la_sortie() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());
    let manual = |on: bool| {
        bench
            .host
            .ask(json!({ "domain": "connectivity", "type": "setManual", "on": on }))
    };
    manual(true);
    // Le pilote du bureau a son propre réseau : le moteur le met en pause (I-11).
    assert!(bench.events().contains(&signal(file, true, false)));
    bench.write(&request, b"fi");
    bench.outcome(file, json!({ "kind": "paused", "bytesKnown": 2 }));
    assert_eq!(bench.state("film")["pausedByUser"], false);
    bench.host.advance(60_000);
    assert!(
        of_type(&bench.events(), "transfer").is_empty(),
        "rien ne repart en mode manuel"
    );
    manual(false);
    let (again, resumed) = transfer(&bench.events());
    assert_eq!((again, &resumed["resumeFrom"]), (file, &json!(2)));
}

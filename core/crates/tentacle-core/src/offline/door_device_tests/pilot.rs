//! Le moteur tire lui-même (`limits.pulls`) : rien n'est demandé à l'app, et tout s'arrête ou reprend.

use serde_json::json;

use super::super::door_engine_tests::kit::{Bench, of_type, original};
use super::{phone, tell};
use crate::host::{PullEnd, PullFailure};
use crate::offline::engine::files::FileStore;

const PART: &str = "/racine/media/film/original-ms1.mkv.part";

/// Un téléphone Android : le moteur y tire toujours lui-même, sans qu'on le lui demande.
fn pulling() -> Bench {
    phone("android", "wifi", json!({}))
}

fn write(bench: &Bench, body: &[u8]) {
    bench.files.write_bytes(PART, body).expect("le tireur écrit");
}

const DONE: PullEnd = PullEnd::Done {
    status: 200,
    retry_after: None,
};

#[test]
fn a_title_goes_all_the_way_without_asking_the_app_anything() {
    let bench = pulling();
    bench.keep(original("film", 4));
    bench.host.settle();
    assert!(of_type(&bench.events(), "transfer").is_empty());
    let asked = bench.host.puller.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0].part_path.as_str(), asked[0].resume_from), (PART, 0));
    assert!(asked[0].headers.iter().any(|(name, _)| name == "Authorization"));

    bench.host.advance(1_000);
    bench.host.puller.bytes(0, 2);
    bench.host.settle();
    assert_eq!(of_type(&bench.events(), "progress")[0]["bytesDone"], 2);
    write(&bench, b"film");
    bench.host.puller.finish(0, DONE);
    bench.host.settle();
    assert_eq!(bench.state("film")["status"], "complete");
}

#[test]
fn a_pause_and_a_resume_go_through_the_puller() {
    let bench = pulling();
    let file = bench.keep(original("film", 4));
    bench.host.settle();
    write(&bench, b"fi");
    bench.host.puller.bytes(0, 2);
    bench.ask("pause", json!({ "fileId": file }));
    bench.host.settle();
    assert!(
        of_type(&bench.events(), "signal").is_empty(),
        "l'app n'a rien à arrêter"
    );
    assert_eq!(bench.state("film")["status"], "paused");
    bench.ask("resume", json!({ "fileId": file }));
    bench.host.settle();
    let asked = bench.host.puller.asked();
    assert_eq!((asked.len(), asked[1].resume_from), (2, 2));
}

/// Le Wi-Fi perdu coupe le tirage, le moteur attend ; le Wi-Fi revenu, il repart d'où il en était.
#[test]
fn a_lost_wifi_waits_and_picks_up_where_it_was() {
    let bench = pulling();
    bench.keep(original("film", 4));
    bench.host.settle();
    write(&bench, b"fil");
    bench.host.puller.bytes(0, 3);
    tell(&bench, "android", "cellular", false);
    bench.host.settle();
    assert_eq!(bench.state("film")["status"], "paused");
    tell(&bench, "android", "wifi", false);
    bench.host.settle();
    let asked = bench.host.puller.asked();
    assert_eq!((asked.len(), asked[1].resume_from), (2, 3));
}

#[test]
fn a_cut_is_taken_up_again_by_the_engine_alone() {
    let bench = pulling();
    bench.keep(original("film", 4));
    bench.host.settle();
    write(&bench, b"fi");
    bench.host.puller.finish(
        0,
        PullEnd::Failed {
            failure: PullFailure::Network,
            bytes: 2,
        },
    );
    bench.host.settle();
    assert_eq!(bench.host.puller.asked().len(), 1);
    bench.host.advance(120_000);
    let asked = bench.host.puller.asked();
    assert_eq!((asked.len(), asked[1].resume_from), (2, 2));
}

/// « Reprendre » touché avant que le tirage ait lâché son fichier : il repart, et deux n'écrivent jamais ensemble.
#[test]
fn a_quick_resume_waits_for_the_file_to_be_free() {
    let bench = pulling();
    bench.host.puller.holds_on.set(true);
    let file = bench.keep(original("film", 4));
    bench.host.settle();
    bench.ask("pause", json!({ "fileId": file }));
    bench.ask("resume", json!({ "fileId": file }));
    bench.host.advance(500);
    assert_eq!(bench.host.puller.asked().len(), 1, "le premier tient encore le fichier");
    bench.host.puller.finish(0, PullEnd::Paused { bytes: 0 });
    bench.host.advance(500);
    assert_eq!(bench.host.puller.asked().len(), 2);
}

/// Un ordinateur le demande à l'ouverture (`limits.pulls`).
#[test]
fn a_computer_asks_for_it_when_it_opens() {
    let bench = Bench::server();
    bench.open(json!({ "pulls": true }));
    bench.keep(original("film", 4));
    bench.host.settle();
    assert!(of_type(&bench.events(), "transfer").is_empty());
    assert_eq!(bench.host.puller.asked().len(), 1);
}

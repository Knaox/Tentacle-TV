//! L'orchestrateur et la préparation de l'Allégé tenue par le serveur
//! (capacité `offline.serverPrepare`, `serverPrepare.test.ts`).

use super::engine_bench::{bench, calls, cut, direct, done, server, server_preparing, transfer, transfers};
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::engine_types::EngineOutput;
use crate::offline::engine::queue::set_expected_size;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};

#[test]
fn a_cut_light_file_resumes_its_server_preparation_by_range_then_has_it_released() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Light, 1);
    // La taille d'un Allégé n'est qu'une ESTIMATION : un morceau de cette taille n'est pas un fichier complet.
    set_expected_size(bench.engine.db(), file, 4, 2).expect("taille estimée");
    let (_, request) = transfer(&bench.engine.start(server_preparing(), 10).expect("démarrage"));
    assert!(request.url.contains("/api/downloads/prepared/film?") && request.url.ends_with("&tag=appareil"));
    bench.write(&request, b"alle");
    let after = bench.outcome(file, cut(4), 1_000);
    // Une coupure ne fait rien effacer : la préparation continue pour la reprise.
    assert!(calls(&after).is_empty());
    let (_, resumed) = transfer(&bench.engine.sweep_retries(6_000).expect("balayage"));
    assert_eq!(resumed.resume_from, 4);
    let done_out = bench.deliver(file, &resumed, b"ge", 6_100);
    assert_eq!(bench.row(file).status, OfflineStatus::Complete);
    // Arrivé chez nous : le serveur efface sa préparation.
    let released = calls(&done_out);
    assert_eq!(released.len(), 1);
    assert!(released[0].url.contains("/api/downloads/prepared/film?") && !released[0].url.contains("tag="));
}

#[test]
fn without_the_capability_a_light_file_restarts_from_zero_and_releases_nothing() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Light, 1);
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    assert!(request.url.contains("/api/downloads/light/film?"));
    bench.write(&request, b"alle");
    bench.outcome(file, cut(4), 1_000);
    let (_, again) = transfer(&bench.engine.sweep_retries(6_000).expect("balayage"));
    assert_eq!((again.resume_from, again.forget_resume_state), (0, true));
    assert!(calls(&bench.deliver(file, &again, b"allege", 6_100)).is_empty());
}

#[test]
fn a_pause_never_releases_the_server_preparation() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Light, 1);
    let (_, request) = transfer(&bench.engine.start(server_preparing(), 10).expect("démarrage"));
    bench.write(&request, b"alle");
    bench.engine.pause(file, 20).expect("pause");
    assert!(calls(&bench.outcome(file, HostOutcome::Paused { bytes_known: 4 }, 30)).is_empty());
    // L'annulation, elle, la rend.
    bench.engine.resume(file, 40).expect("reprise");
    bench.engine.cancel(file, 50).expect("annulation");
    assert_eq!(calls(&bench.outcome(file, HostOutcome::Canceled, 60)).len(), 1);
}

#[test]
fn in_direct_mode_a_title_only_the_server_can_serve_is_unavailable() {
    let mut bench = bench();
    let file = bench.add("titre", OfflineVariant::Original, 1);
    bench
        .engine
        .db()
        .execute(
            "UPDATE files SET source_path = '/api/plugins/x/offline/1' WHERE id = ?",
            [file],
        )
        .expect("un titre d'extension");
    assert!(transfers(&bench.engine.start(direct(), 10).expect("démarrage")).is_empty());
    assert_eq!(bench.row(file).error_code.as_deref(), Some("unavailable"));
    // Avec le serveur, le même titre part de la route qu'il nomme.
    let mut bench = super::engine_bench::bench();
    let file = bench.add("titre", OfflineVariant::Original, 1);
    bench
        .engine
        .db()
        .execute(
            "UPDATE files SET source_path = '/api/plugins/x/offline/1' WHERE id = ?",
            [file],
        )
        .expect("un titre d'extension");
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    assert_eq!(request.url, "https://tentacle.test/api/plugins/x/offline/1");
    assert_eq!(bench.row(file).phase.as_deref(), Some("prepare"));
    // La première réponse 2xx ouvre le transfert : « Préparation… » tombe.
    bench
        .engine
        .on_driver_headers(file, 200, None, None, 20)
        .expect("en-têtes");
    assert_eq!(bench.row(file).phase, None);
    assert_eq!(
        bench
            .deliver(file, &request, b"titre", 30)
            .iter()
            .filter(|output| **output == EngineOutput::Changed)
            .count(),
        1
    );
    assert_eq!(
        done(200),
        HostOutcome::Done {
            status: 200,
            retry_after: None
        }
    );
}

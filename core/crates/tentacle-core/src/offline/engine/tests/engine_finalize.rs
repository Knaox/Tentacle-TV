//! L'orchestrateur : la finalisation de l'Allégé par la plateforme, et ce
//! qui tient la plateforme quand le serveur prépare (`engine.test.ts`,
//! `engineHold.test.ts`).

use super::engine_bench::{bench, finalize_requests, server, transfer, transfers};
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::end::FinalizeVerdict;
use crate::offline::engine::engine_types::{EngineLimits, EngineOutput};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::light_index::remuxed_path;
use crate::offline::engine::light_index::tests::{fragmented, whole};
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};

const LIGHT: &str = "/racine/media/film/light.mp4";

/// Déjà lisible : rien à demander à la plateforme, rien à recopier ; seul `hev1` devient `hvc1`.
#[test]
fn a_light_file_that_already_has_its_index_is_ready_at_once() {
    let mut bench = bench();
    let limits = EngineLimits {
        finalizes_light: true,
        ..EngineLimits::default()
    };
    bench.engine.set_limits(limits, 0).expect("réglage");
    let light = bench.add("film", OfflineVariant::Light, 1);
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    let after = bench.deliver(light, &request, &whole(true), 20);
    assert!(finalize_requests(&after).is_empty());
    let ready = bench.row(light);
    assert_eq!((ready.status, ready.phase), (OfflineStatus::Complete, None));
    let film = bench.files.text(LIGHT).expect("le film");
    assert!(film.contains("hvc1") && !film.contains("hev1"));
}

#[test]
fn a_light_file_is_finalized_by_the_platform_before_complete_never_an_original() {
    let mut bench = bench();
    let limits = EngineLimits {
        finalizes_light: true,
        ..EngineLimits::default()
    };
    bench.engine.set_limits(limits, 0).expect("réglage");
    let light = bench.add("film", OfflineVariant::Light, 1);
    let original = bench.add("autre", OfflineVariant::Original, 2);
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    let after = bench.deliver(light, &request, &fragmented(), 20);
    assert_eq!(finalize_requests(&after), [light]);
    // Pas encore « prêt » : la phase est écrite AVANT l'appel natif.
    let waiting = bench.row(light);
    assert_eq!(
        (waiting.status, waiting.phase.as_deref(), waiting.bytes_done),
        (
            OfflineStatus::Downloading,
            Some("finalize"),
            i64::try_from(fragmented().len()).expect("petit")
        )
    );
    bench
        .files
        .write_bytes(&remuxed_path(LIGHT), &whole(true))
        .expect("le remux écrit à côté");
    let after = bench
        .engine
        .on_finalized(light, FinalizeVerdict::Ok, 30)
        .expect("finalisation");
    let ready = bench.row(light);
    assert_eq!(
        (ready.status, ready.phase, ready.bytes_done),
        (
            OfflineStatus::Complete,
            None,
            i64::try_from(whole(true).len()).expect("petit")
        )
    );
    assert!(
        !bench.files.exists(&remuxed_path(LIGHT)),
        "il a pris la place de l'original"
    );
    // L'Original suivant n'est jamais finalisé.
    let (_, request) = transfer(&after);
    assert!(finalize_requests(&bench.deliver(original, &request, b"film", 40)).is_empty());
    assert_eq!(bench.row(original).status, OfflineStatus::Complete);
}

#[test]
fn a_failed_finalization_keeps_the_media_and_resuming_it_fetches_nothing() {
    let mut bench = bench();
    let limits = EngineLimits {
        finalizes_light: true,
        ..EngineLimits::default()
    };
    bench.engine.set_limits(limits, 0).expect("réglage");
    let light = bench.add("film", OfflineVariant::Light, 1);
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    bench.deliver(light, &request, &fragmented(), 20);
    bench
        .engine
        .on_finalized(light, FinalizeVerdict::Failed, 30)
        .expect("finalisation");
    let failed = bench.row(light);
    assert_eq!(
        (failed.status, failed.error_code.as_deref()),
        (OfflineStatus::Error, Some("finalize"))
    );
    assert_eq!(
        (failed.phase.as_deref(), failed.next_retry_at),
        (Some("finalize"), Some(5_030))
    );
    assert!(bench.files.exists("/racine/media/film/light.mp4"));
    // La relance ne retélécharge rien : seul le remux est rejoué.
    let retried = bench.engine.sweep_retries(5_030).expect("balayage");
    assert!(transfers(&retried).is_empty());
    assert_eq!(finalize_requests(&retried), [light]);
    // Une finalisation interrompue par un arrêt de l'application se termine au redémarrage.
    let mut restarted = super::engine_bench::bench();
    restarted
        .engine
        .set_limits(
            EngineLimits {
                finalizes_light: true,
                ..EngineLimits::default()
            },
            0,
        )
        .expect("réglage");
    let light = restarted.add("film", OfflineVariant::Light, 1);
    let (_, request) = transfer(&restarted.engine.start(server(), 10).expect("démarrage"));
    restarted.deliver(light, &request, &fragmented(), 20);
    let again = restarted
        .engine
        .start(server(), 99)
        .expect("second démarrage, moteur vivant");
    assert!(transfers(&again).is_empty() && finalize_requests(&again).is_empty());
}

#[test]
fn an_unusable_media_is_discarded_and_a_silent_one_is_not_retried() {
    for (verdict, code) in [
        (FinalizeVerdict::Unusable, "integrity"),
        (FinalizeVerdict::NoAudio, "audio"),
    ] {
        let mut bench = bench();
        bench
            .engine
            .set_limits(
                EngineLimits {
                    finalizes_light: true,
                    ..EngineLimits::default()
                },
                0,
            )
            .expect("réglage");
        let light = bench.add("film", OfflineVariant::Light, 1);
        let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
        // Sans index, la plateforme n'est même pas dérangée ; muet, c'est son remux qui le dit.
        let body = if verdict == FinalizeVerdict::Unusable {
            b"coupe".to_vec()
        } else {
            fragmented()
        };
        let asked = finalize_requests(&bench.deliver(light, &request, &body, 20));
        assert_eq!(asked.is_empty(), verdict == FinalizeVerdict::Unusable);
        if verdict == FinalizeVerdict::NoAudio {
            (bench.files.write_bytes(&remuxed_path(LIGHT), &whole(false))).expect("un remux muet");
            bench
                .engine
                .on_finalized(light, FinalizeVerdict::Ok, 30)
                .expect("finalisation");
        }
        let row = bench.row(light);
        assert_eq!(
            (row.status, row.error_code.as_deref(), row.phase),
            (OfflineStatus::Error, Some(code), None)
        );
        assert_eq!(
            (row.bytes_done, row.next_retry_at),
            (0, None),
            "{code} : jeté, sans relance"
        );
        assert!(!bench.files.exists("/racine/media/film/light.mp4"));
    }
}

#[test]
fn a_server_that_prepares_holds_the_platform_until_the_time_it_gave() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    bench.engine.start(server(), 0).expect("démarrage");
    let wait = HostOutcome::Done {
        status: 503,
        retry_after: Some("30".to_owned()),
    };
    let after = bench.outcome(file, wait, 1_000);
    assert_eq!(
        bench.row(file).next_retry_at,
        Some(31_000),
        "à l'heure dite, sans monter d'une marche"
    );
    let held = bench.engine.held();
    assert!(!held.transferring && held.awaiting_retry && held.awaiting_server);
    assert!(after.contains(&EngineOutput::Held(held)) && after.contains(&EngineOutput::Busy(false)));
    // Mis en pause par l'utilisateur : plus rien ne tient.
    bench.engine.pause(file, 2_000).expect("pause");
    assert_eq!(bench.engine.held(), crate::offline::rules::retry::IDLE_HOLD);
}

//! L'orchestrateur : les gestes de l'utilisateur, l'activité, les pauses
//! système (`engine.test.ts`, `engineActivity.test.ts`) — dans les deux modes.

use super::engine_bench::{bench, both, done, server, transfer, transfers};
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::engine_types::{EngineLimits, EngineOutput};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::transfer::TransferFlags;

#[test]
fn without_credentials_nothing_starts_and_nothing_counts() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    assert!(transfers(&bench.engine.enqueued(2).expect("mise en file")).is_empty());
    assert_eq!(bench.row(file).status, OfflineStatus::Queued);
    assert_eq!(bench.engine.pending().ok(), Some(0));
    // Sans identifiants, la reprise des pauses système ne touche à rien.
    assert!(bench.engine.resume_system_pauses(3).expect("reprise").is_empty());
}

#[test]
fn busy_is_signalled_at_transitions_only_once_in_and_once_out() {
    for (mode, provider) in both() {
        let mut bench = bench();
        // Rien à transférer : rien n'est signalé.
        let idle = bench.engine.start(provider.clone(), 0).expect("démarrage");
        assert!(
            !idle.iter().any(|output| matches!(output, EngineOutput::Busy(_))),
            "{mode}"
        );
        let first = bench.add("film", OfflineVariant::Original, 1);
        let second = bench.add("suite", OfflineVariant::Original, 2);
        let started = bench.engine.enqueued(10).expect("mise en file");
        assert_eq!(
            started
                .iter()
                .filter(|output| **output == EngineOutput::Busy(true))
                .count(),
            1,
            "{mode}"
        );
        let (_, request) = transfer(&started);
        // Le premier finit, le second part dans le même tour : toujours occupé, aucun signal.
        let between = bench.deliver(first, &request, b"film", 20);
        assert!(
            !between.iter().any(|output| matches!(output, EngineOutput::Busy(_))),
            "{mode}"
        );
        let (_, request) = transfer(&between);
        let ended = bench.deliver(second, &request, b"suite", 30);
        assert_eq!(
            ended
                .iter()
                .filter(|output| **output == EngineOutput::Busy(false))
                .count(),
            1,
            "{mode}"
        );
    }
}

#[test]
fn pausing_a_queued_transfer_takes_it_out_and_resuming_requeues_and_relaunches() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let running = bench.add("film", OfflineVariant::Original, 1);
        let waiting = bench.add("suite", OfflineVariant::Original, 2);
        let (_, request) = transfer(&bench.engine.start(provider, 10).expect("démarrage"));
        bench.engine.pause(waiting, 11).expect("pause");
        assert_eq!(bench.row(waiting).status, OfflineStatus::Paused);
        // La place libérée ne va pas à un titre en pause explicite.
        assert!(
            transfers(&bench.deliver(running, &request, b"film", 20)).is_empty(),
            "{mode}"
        );
        // Ni le redémarrage ni le retour des conditions ne défont une pause voulue.
        bench.engine.resume_system_pauses(21).expect("reprise système");
        assert_eq!(bench.row(waiting).status, OfflineStatus::Paused, "{mode}");
        let (file_id, _) = transfer(&bench.engine.resume(waiting, 22).expect("reprise"));
        assert_eq!(file_id, waiting);
    }
}

#[test]
fn canceling_in_flight_signals_the_driver_writes_the_intent_at_once_and_schedules_nothing() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        let (_, request) = transfer(&bench.engine.start(provider.clone(), 10).expect("démarrage"));
        bench.write(&request, b"fil");
        let signalled = bench.engine.cancel(file, 20).expect("annulation");
        let flags = TransferFlags {
            cancel: true,
            pause: false,
        };
        assert!(
            signalled.contains(&EngineOutput::Signal { file_id: file, flags }),
            "{mode}"
        );
        // L'intention est en base tout de suite : une application tuée ici ne la relancera pas.
        assert_eq!(bench.row(file).status, OfflineStatus::Canceled, "{mode}");
        // Le pilote coupé net lève : ce n'est pas une panne, et rien n'est relancé.
        bench.outcome(file, HostOutcome::Threw, 30);
        let row = bench.row(file);
        assert_eq!(
            (row.status, row.next_retry_at, row.bytes_done),
            (OfflineStatus::Canceled, None, 0),
            "{mode}"
        );
        assert!(!bench.files.exists(&request.part_path));
        // Une ligne annulée survit au redémarrage du moteur.
        assert!(
            transfers(&bench.engine.start(provider, 40).expect("redémarrage")).is_empty(),
            "{mode}"
        );
        assert_eq!(bench.row(file).status, OfflineStatus::Canceled);
    }
}

#[test]
fn a_pause_in_flight_that_ends_with_an_exception_stays_a_pause() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        let (_, request) = transfer(&bench.engine.start(provider, 10).expect("démarrage"));
        bench.write(&request, b"fil");
        bench.engine.pause(file, 20).expect("pause");
        // Encore en vol : le statut ne bouge qu'à la fin du transfert.
        assert_eq!(bench.row(file).status, OfflineStatus::Downloading, "{mode}");
        bench.outcome(file, HostOutcome::Threw, 30);
        let row = bench.row(file);
        assert_eq!(
            (row.status, row.bytes_done, row.next_retry_at),
            (OfflineStatus::Paused, 3, None),
            "{mode}"
        );
        assert!(
            bench.files.exists(&request.part_path),
            "{mode} : la pause garde le .part"
        );
    }
}

#[test]
fn canceling_a_transfer_that_never_started_marks_it_canceled() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    let out = bench.engine.cancel(file, 5).expect("annulation");
    assert_eq!(bench.row(file).status, OfflineStatus::Canceled);
    assert!(out.contains(&EngineOutput::Changed));
}

#[test]
fn a_system_suspension_sets_aside_the_running_and_the_queued_without_marking_a_user_pause() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let running = bench.add("film", OfflineVariant::Original, 1);
        let waiting = bench.add("suite", OfflineVariant::Original, 2);
        let (_, request) = transfer(&bench.engine.start(provider, 10).expect("démarrage"));
        bench.write(&request, b"fil");
        let out = bench.engine.suspend_for_system(20).expect("suspension");
        let flags = TransferFlags {
            cancel: false,
            pause: true,
        };
        assert!(
            out.contains(&EngineOutput::Signal {
                file_id: running,
                flags
            }),
            "{mode}"
        );
        assert_eq!(bench.row(waiting).status, OfflineStatus::Paused);
        // Le transfert se met en pause pendant que les conditions manquent : il y reste.
        bench.outcome(running, HostOutcome::Paused { bytes_known: 3 }, 30);
        assert_eq!(bench.row(running).status, OfflineStatus::Paused, "{mode}");
        // Au retour des conditions, tout repart — rien n'était une pause voulue.
        let (file_id, resumed) = transfer(&bench.engine.resume_system_pauses(40).expect("reprise"));
        assert_eq!((file_id, resumed.resume_from), (running, 3), "{mode}");
        assert_eq!(bench.row(waiting).status, OfflineStatus::Queued);
    }
}

#[test]
fn a_transfer_that_pauses_after_conditions_returned_restarts_by_itself() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    let (_, request) = transfer(&bench.engine.start(server(), 10).expect("démarrage"));
    bench.write(&request, b"fil");
    bench.engine.suspend_for_system(20).expect("suspension");
    // Les conditions reviennent AVANT que le transfert ait fini de se mettre en pause :
    // la relance n'a rien trouvé à relancer.
    assert!(transfers(&bench.engine.resume_system_pauses(25).expect("reprise")).is_empty());
    let after = bench.outcome(file, HostOutcome::Paused { bytes_known: 3 }, 30);
    assert_eq!(
        transfer(&after).1.resume_from,
        3,
        "il repart de lui-même, sans attendre un évènement"
    );
}

#[test]
fn a_second_start_never_relaunches_a_running_transfer() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        bench.engine.start(provider.clone(), 10).expect("démarrage");
        // Reconnexion, moteur vivant : le transfert qui tourne n'est pas « interrompu ».
        assert!(
            transfers(&bench.engine.start(provider, 20).expect("reconnexion")).is_empty(),
            "{mode}"
        );
        assert_eq!(bench.row(file).status, OfflineStatus::Downloading);
        assert!(bench.engine.is_active(file));
    }
}

#[test]
fn a_platform_that_forbids_transfers_keeps_the_queue_as_system_pauses_until_it_allows_them() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        let forbidden = EngineLimits {
            can_transfer: Some(false),
            ..EngineLimits::default()
        };
        bench.engine.set_limits(forbidden, 5).expect("réglage");
        // Réseau cellulaire quand seul le Wi-Fi est autorisé : rien ne part.
        assert!(
            transfers(&bench.engine.start(provider, 10).expect("démarrage")).is_empty(),
            "{mode}"
        );
        assert_eq!(bench.row(file).status, OfflineStatus::Paused);
        bench.engine.set_limits(EngineLimits::default(), 20).expect("réglage");
        assert_eq!(
            transfers(&bench.engine.resume_system_pauses(21).expect("reprise")).len(),
            1,
            "{mode}"
        );
    }
}

#[test]
fn a_repairable_error_restarts_by_itself_three_times_then_waits_for_a_gesture() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    let (_, request) = transfer(&bench.engine.start(server(), 0).expect("démarrage"));
    // Le renommage final échoue (disque momentanément occupé) : une erreur réparable.
    bench.files.fail_rename.set(true);
    bench.deliver(file, &request, b"film", 100);
    let failed = bench.row(file);
    assert_eq!(
        (failed.status, failed.error_code.as_deref(), failed.next_retry_at),
        (OfflineStatus::Error, Some("io"), Some(5_100))
    );
    bench.files.fail_rename.set(false);
    let (_, retried) = transfer(&bench.engine.sweep_retries(5_100).expect("balayage"));
    // Le `.part` est toujours là, entier : la reprise le demande à sa suite.
    assert_eq!(retried.resume_from, 4);
    bench.outcome(file, done(206), 5_200);
    let row = bench.row(file);
    assert_eq!((row.status, row.retry_count), (OfflineStatus::Complete, 0));
}

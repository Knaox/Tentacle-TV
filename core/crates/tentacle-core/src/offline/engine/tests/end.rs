//! La fin d'un transfert traduite en statut, la finalisation et les gestes
//! (`engineEnd`, `engineGestures` ; scénarios de `retry.test.ts` et `engine.test.ts`).

use crate::offline::engine::end::{
    EndContext, FinalizeVerdict, apply_end, begin_finalize, conclude_finalize, media_awaiting_finalize,
};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::gestures::{cancel_file, pause_file, resume_file};
use crate::offline::engine::queue::{get_file, set_phase, set_status};
use crate::offline::engine::retry::RETRY_DELAYS_MS;
use crate::offline::engine::rows::{OfflineFile, OfflineStatus, OfflineVariant};
use crate::offline::engine::testing::{database, enqueue, memory_volume};
use crate::offline::engine::transfer::{FailureCode, TransferEnd, TransferFlags};

fn ctx(now_ms: i64) -> EndContext<'static> {
    EndContext {
        now_ms,
        system_suspended: false,
        can_transfer: None,
        retry_delays_ms: &RETRY_DELAYS_MS,
        network_retry_at: None,
    }
}

fn row(db: &rusqlite::Connection, file_id: i64) -> OfflineFile {
    get_file(db, file_id).expect("lecture").expect("présent")
}

#[test]
fn a_success_clears_a_counter_inherited_from_earlier_failures() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    apply_end(&db, file, TransferEnd::failed(FailureCode::Io, 10), &ctx(100)).expect("fin");
    let failed = row(&db, file);
    assert_eq!(
        (failed.status, failed.error_code.as_deref()),
        (OfflineStatus::Error, Some("io"))
    );
    assert_eq!(
        (failed.retry_count, failed.next_retry_at, failed.bytes_done),
        (1, Some(5_100), 10)
    );
    apply_end(&db, file, TransferEnd::Complete { final_size: 40 }, &ctx(200)).expect("fin");
    let done = row(&db, file);
    assert_eq!(
        (done.status, done.bytes_done, done.retry_count, done.next_retry_at),
        (OfflineStatus::Complete, 40, 0, None)
    );
}

#[test]
fn a_network_cut_is_a_system_pause_dated_by_the_engine_not_an_error() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    let context = EndContext {
        network_retry_at: Some(5_500),
        ..ctx(500)
    };
    apply_end(&db, file, TransferEnd::failed(FailureCode::Network, 12), &context).expect("fin");
    let cut = row(&db, file);
    assert_eq!(
        (cut.status, cut.error_code, cut.bytes_done),
        (OfflineStatus::Paused, None, 12)
    );
    // Aucune des trois tentatives des vraies erreurs n'est consommée.
    assert_eq!(
        (cut.retry_count, cut.next_retry_at, cut.last_error_at),
        (0, Some(5_500), Some(500))
    );
}

#[test]
fn a_system_pause_that_lands_after_conditions_returned_goes_back_to_the_queue() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    apply_end(&db, file, TransferEnd::Paused { bytes_done: 5 }, &ctx(10)).expect("fin");
    assert_eq!(row(&db, file).status, OfflineStatus::Queued);
    // Conditions toujours absentes : la pause reste.
    for context in [
        EndContext {
            system_suspended: true,
            ..ctx(11)
        },
        EndContext {
            can_transfer: Some(false),
            ..ctx(11)
        },
    ] {
        apply_end(&db, file, TransferEnd::Paused { bytes_done: 5 }, &context).expect("fin");
        assert_eq!(row(&db, file).status, OfflineStatus::Paused);
    }
    // Une pause explicite reste en pause, conditions réunies ou non.
    pause_file(&db, file, None, 12).expect("pause");
    apply_end(&db, file, TransferEnd::Paused { bytes_done: 5 }, &ctx(13)).expect("fin");
    assert_eq!(row(&db, file).status, OfflineStatus::Paused);
}

#[test]
fn a_line_already_canceled_is_never_overwritten() {
    let db = database();
    let (_, volume) = memory_volume();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    set_status(&db, file, OfflineStatus::Downloading, None, 2).expect("statut");
    let mut flags = TransferFlags::default();
    cancel_file(&db, &volume, file, Some(&mut flags), 3).expect("annulation");
    assert!(flags.cancel);
    assert_eq!(row(&db, file).status, OfflineStatus::Canceled);
    // Le pilote coupé net rend une panne : elle ne recouvre pas l'annulation.
    apply_end(&db, file, TransferEnd::failed(FailureCode::Unexpected, 9), &ctx(4)).expect("fin");
    let canceled = row(&db, file);
    assert_eq!(
        (canceled.status, canceled.next_retry_at, canceled.bytes_done),
        (OfflineStatus::Canceled, None, 0)
    );
}

#[test]
fn exhausted_finalize_retries_drop_the_phase_so_resume_restarts_from_the_transfer() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Light, "u1", 1);
    set_phase(&db, file, Some("finalize"), 2).expect("phase");
    for attempt in 0..3 {
        apply_end(
            &db,
            file,
            TransferEnd::failed(FailureCode::Finalize, 50),
            &ctx(100 + attempt),
        )
        .expect("fin");
        assert_eq!(row(&db, file).phase.as_deref(), Some("finalize"), "essai {attempt}");
    }
    apply_end(&db, file, TransferEnd::failed(FailureCode::Finalize, 50), &ctx(200)).expect("fin");
    assert_eq!(row(&db, file).phase, None);
    // Sans échelle de relances, rien n'a été épuisé : la phase reste.
    set_phase(&db, file, Some("finalize"), 201).expect("phase");
    let bench = EndContext {
        retry_delays_ms: &[],
        ..ctx(202)
    };
    apply_end(&db, file, TransferEnd::failed(FailureCode::Finalize, 50), &bench).expect("fin");
    assert_eq!(row(&db, file).phase.as_deref(), Some("finalize"));
}

#[test]
fn a_user_pause_is_not_an_attempt_and_a_resume_starts_afresh() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    apply_end(&db, file, TransferEnd::failed(FailureCode::Io, 0), &ctx(10)).expect("fin");
    pause_file(&db, file, None, 11).expect("pause");
    // En erreur, pas en file : le statut ne bouge pas, mais le compteur retombe.
    let paused = row(&db, file);
    assert_eq!(
        (paused.status, paused.retry_count, paused.next_retry_at),
        (OfflineStatus::Error, 0, None)
    );
    resume_file(&db, file, 12).expect("reprise");
    assert_eq!(row(&db, file).status, OfflineStatus::Queued);
    // Un fichier en file se met en pause directement ; complet, la reprise ne fait rien.
    pause_file(&db, file, None, 13).expect("pause");
    assert_eq!(row(&db, file).status, OfflineStatus::Paused);
    set_status(&db, file, OfflineStatus::Complete, None, 14).expect("statut");
    resume_file(&db, file, 15).expect("reprise");
    assert_eq!(row(&db, file).status, OfflineStatus::Complete);
}

#[test]
fn canceling_out_of_flight_removes_the_media_and_its_part() {
    let db = database();
    let (files, volume) = memory_volume();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    files
        .write_bytes("/racine/media/a/original.mkv.part", b"reste")
        .expect("un reste");
    set_phase(&db, file, Some("finalize"), 2).expect("phase");
    cancel_file(&db, &volume, file, None, 3).expect("annulation");
    assert!(!files.exists("/racine/media/a/original.mkv.part"));
    let canceled = row(&db, file);
    assert_eq!(
        (canceled.status, canceled.phase, canceled.bytes_done),
        (OfflineStatus::Canceled, None, 0)
    );
    cancel_file(&db, &volume, 404, None, 4).expect("un fichier inconnu ne casse rien");
}

#[test]
fn finalize_writes_its_phase_first_and_each_verdict_has_its_end() {
    let db = database();
    let (files, volume) = memory_volume();
    let file = enqueue(&db, "a", OfflineVariant::Light, "u1", 1);
    let media = "/racine/media/a/light.mp4";
    let begin = |now| {
        files.write_bytes(media, b"fragmente").expect("le média reçu");
        begin_finalize(&db, &volume, file, "media/a/light.mp4", 9, now).expect("début")
    };
    // Échec : la phase RESTE, la reprise sautera le transfert.
    let target = begin(10);
    assert_eq!(row(&db, file).phase.as_deref(), Some("finalize"));
    let failed = conclude_finalize(&db, &volume, file, &target, 9, FinalizeVerdict::Failed, 11).expect("fin");
    assert_eq!(failed, TransferEnd::failed(FailureCode::Finalize, 9));
    assert_eq!(
        media_awaiting_finalize(&db, &volume, file, Some("finalize"), "media/a/light.mp4", 12).ok(),
        Some(Some(9))
    );
    // Sans index : jeté, on repart du transfert. Sans son : jeté, et on le dit.
    for (verdict, code) in [
        (FinalizeVerdict::Unusable, FailureCode::Integrity),
        (FinalizeVerdict::NoAudio, FailureCode::Audio),
    ] {
        let target = begin(20);
        let end = conclude_finalize(&db, &volume, file, &target, 9, verdict, 21).expect("fin");
        assert_eq!(end, TransferEnd::failed(code, 0));
        assert!(!files.exists(media));
        assert_eq!(row(&db, file).phase, None);
    }
    // Réussite : la taille est relue APRÈS le remux.
    let target = begin(30);
    files.write_bytes(media, b"indexe!").expect("le remux a réécrit");
    let ok = conclude_finalize(&db, &volume, file, &target, 9, FinalizeVerdict::Ok, 31).expect("fin");
    assert_eq!(ok, TransferEnd::Complete { final_size: 7 });
    // Une phase `finalize` dont le fichier a disparu est effacée.
    set_phase(&db, file, Some("finalize"), 40).expect("phase");
    files.remove(media).expect("le média disparaît");
    assert_eq!(
        media_awaiting_finalize(&db, &volume, file, Some("finalize"), "media/a/light.mp4", 41).ok(),
        Some(None)
    );
    assert_eq!(row(&db, file).phase, None);
}

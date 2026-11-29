//! La politique de transfert : nominal, reprise, intégrité, erreurs
//! (`transfer.test.ts`, `transferPolicy.test.ts`).

use crate::offline::engine::files::FileStore;
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::testing::{FINAL, PART, job, memory_volume};
use crate::offline::engine::transfer::{
    DriverFailure, DriverOutcome, DriverRequest, FailureCode, TransferEnd, TransferFlags, TransferJob, TransferRun,
    TransferStart, start_transfer,
};

pub fn started(files: &dyn FileStore, job: TransferJob) -> (Box<TransferRun>, DriverRequest) {
    match start_transfer(files, job, 0) {
        TransferStart::Started(run, request) => (run, request),
        TransferStart::Ended(end) => panic!("le transfert aurait dû partir : {end:?}"),
    }
}

pub fn done(status: i64) -> DriverOutcome {
    DriverOutcome::Done {
        status,
        retry_after_ms: None,
    }
}

const NO_GESTURE: TransferFlags = TransferFlags {
    cancel: false,
    pause: false,
};

#[test]
fn it_creates_the_item_folder_nobody_else_does() {
    let (files, _) = memory_volume();
    let _ = started(files.as_ref(), job(OfflineVariant::Original, None));
    assert!(files.has_dir("/racine/media/film"));
    files.fail_mkdirp.set(true);
    let refused = start_transfer(files.as_ref(), job(OfflineVariant::Original, None), 0);
    assert!(matches!(refused, TransferStart::Ended(end) if end == TransferEnd::failed(FailureCode::Io, 0)));
}

#[test]
fn it_writes_then_renames() {
    let (files, _) = memory_volume();
    let (run, request) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    assert_eq!((request.part_path.as_str(), request.resume_from), (PART, 0));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let conclusion = run.conclude(files.as_ref(), done(200), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::Complete { final_size: 4 });
    assert_eq!(files.text(FINAL).as_deref(), Some("film"));
    assert!(!files.exists(PART));
}

#[test]
fn an_empty_body_is_an_integrity_failure_not_an_empty_file() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Light, None));
    files.write_bytes(PART, b"").expect("le pilote crée le fichier");
    let conclusion = run.conclude(files.as_ref(), done(200), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Integrity, 0));
    assert!(!files.exists(PART) && !files.exists(FINAL));
}

#[test]
fn the_original_resumes_where_it_was_and_the_driver_sets_the_range() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"fil").expect("un reste de transfert");
    let (run, request) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    assert_eq!(request.resume_from, 3);
    assert!(!request.forget_resume_state);
    // Le pilote pose lui-même la plage : deux en-têtes `Range` seraient un défaut.
    assert!(
        request
            .headers
            .iter()
            .all(|(name, _)| !name.eq_ignore_ascii_case("range"))
    );
    files.append_bytes(PART, b"m").expect("le pilote reprend");
    let conclusion = run.conclude(files.as_ref(), done(206), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::Complete { final_size: 4 });
}

#[test]
fn an_ignored_range_restarts_from_zero_as_a_system_pause() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"fil").expect("un reste de transfert");
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    let outcome = DriverOutcome::Failed {
        cause: DriverFailure::RangeIgnored,
        bytes_known: 3,
    };
    let conclusion = run.conclude(files.as_ref(), outcome, NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Network, 0));
    assert!(!files.exists(PART));
}

#[test]
fn a_part_already_complete_is_not_fetched_again() {
    // Le transfert s'est achevé pendant que l'application dormait (iPhone verrouillé).
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"film").expect("le .part complet");
    let start = start_transfer(files.as_ref(), job(OfflineVariant::Original, Some(4)), 0);
    assert!(matches!(
        start,
        TransferStart::Ended(TransferEnd::Complete { final_size: 4 })
    ));
    assert_eq!(files.text(FINAL).as_deref(), Some("film"));
    // Le renommage refusé est une erreur d'entrée-sortie, octets gardés.
    files.write_bytes(PART, b"film").expect("le .part complet");
    files.fail_rename.set(true);
    let refused = start_transfer(files.as_ref(), job(OfflineVariant::Original, Some(4)), 0);
    assert!(matches!(refused, TransferStart::Ended(end) if end == TransferEnd::failed(FailureCode::Io, 4)));
}

#[test]
fn the_light_variant_always_restarts_from_zero() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"reste").expect("un reste de transcodage");
    let (_, request) = started(files.as_ref(), job(OfflineVariant::Light, Some(5)));
    assert_eq!(request.resume_from, 0);
    assert!(request.forget_resume_state);
    assert!(!files.exists(PART));
}

#[test]
fn a_preparation_held_by_the_server_resumes_by_range() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"reste").expect("un reste de préparation");
    let prepared = TransferJob {
        resumable: Some(true),
        ..job(OfflineVariant::Light, Some(5))
    };
    // Reprise, et jamais « déjà complet » : la taille d'un Allégé n'est qu'une estimation.
    let (_, request) = started(files.as_ref(), prepared);
    assert_eq!(request.resume_from, 5);
}

#[test]
fn a_size_other_than_announced_discards_the_file() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let conclusion = run.conclude(files.as_ref(), done(200), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Integrity, 0));
    assert!(!files.exists(PART) && !files.exists(FINAL));
}

#[test]
fn the_light_variant_is_not_size_checked() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Light, Some(10)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let conclusion = run.conclude(files.as_ref(), done(200), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::Complete { final_size: 4 });
}

#[test]
fn http_errors_say_unavailable_for_404_and_network_for_the_rest() {
    for (status, code) in [
        (404, FailureCode::Unavailable),
        (401, FailureCode::Network),
        (403, FailureCode::Network),
        (500, FailureCode::Network),
        (502, FailureCode::Network),
    ] {
        let (files, _) = memory_volume();
        let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
        let conclusion = run.conclude(files.as_ref(), done(status), NO_GESTURE);
        assert_eq!(conclusion.end, TransferEnd::failed(code, 0), "statut {status}");
    }
}

#[test]
fn a_server_that_prepares_says_when_to_come_back() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, None));
    let outcome = DriverOutcome::Done {
        status: 503,
        retry_after_ms: Some(30_000),
    };
    let conclusion = run.conclude(files.as_ref(), outcome, NO_GESTURE);
    let expected = TransferEnd::Failed {
        code: FailureCode::Network,
        bytes_done: 0,
        retry_after_ms: Some(30_000),
    };
    assert_eq!(conclusion.end, expected);
}

#[test]
fn an_error_body_written_into_the_part_is_discarded() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"fil").expect("un reste de transfert");
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    files
        .append_bytes(PART, b"{\"error\":\"Not found\"}")
        .expect("le pilote natif écrit l'erreur");
    let conclusion = run.conclude(files.as_ref(), done(404), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Unavailable, 0));
    assert!(!files.exists(PART));
}

#[test]
fn an_http_error_that_wrote_nothing_keeps_the_part_and_its_resume() {
    let (files, _) = memory_volume();
    files.write_bytes(PART, b"fil").expect("un reste de transfert");
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    let conclusion = run.conclude(files.as_ref(), done(500), NO_GESTURE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Network, 3));
    assert_eq!(files.text(PART).as_deref(), Some("fil"));
}

#[test]
fn a_cut_stream_keeps_what_was_received() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let outcome = DriverOutcome::Failed {
        cause: DriverFailure::Network,
        bytes_known: 2,
    };
    let conclusion = run.conclude(files.as_ref(), outcome, NO_GESTURE);
    // Le disque fait foi, pas le compte du pilote.
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Network, 4));
    assert!(files.exists(PART));
    for (cause, code) in [
        (DriverFailure::DiskFull, FailureCode::DiskFull),
        (DriverFailure::Io, FailureCode::Io),
    ] {
        let (files, _) = memory_volume();
        let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
        let conclusion = run.conclude(
            files.as_ref(),
            DriverOutcome::Failed { cause, bytes_known: 7 },
            NO_GESTURE,
        );
        // iOS ne pose le `.part` qu'à la fin : le compte du pilote fait foi.
        assert_eq!(conclusion.end, TransferEnd::failed(code, 7));
    }
}

#[test]
fn progress_is_throttled_and_the_announced_total_goes_up_once_per_value() {
    let (files, _) = memory_volume();
    let (mut run, _) = started(files.as_ref(), job(OfflineVariant::Original, None));
    assert_eq!(run.on_bytes(1024, 100), None);
    // 700 ms écoulées : persistance, même pour peu d'octets.
    assert_eq!(run.on_bytes(2048, 700), Some(2048));
    assert_eq!(run.on_bytes(4096, 800), None);
    // 4 Mio de plus : persistance, même sans attendre.
    assert_eq!(run.on_bytes(2048 + 4 * 1024 * 1024, 810), Some(2048 + 4 * 1024 * 1024));
    assert_eq!(run.on_total(0), None);
    assert_eq!(run.on_total(9_000), Some(9_000));
    assert_eq!(run.on_total(9_000), None);
    assert_eq!(run.on_total(9_500), Some(9_500));
}

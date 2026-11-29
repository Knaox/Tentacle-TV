//! La politique de transfert : pause, annulation, pilote qui lève, arrêt du
//! transcodage et abandon de la préparation à chaque sortie.

use super::transfer::{done, started};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::testing::{FINAL, PART, job, memory_volume};
use crate::offline::engine::transfer::{
    DriverOutcome, FailureCode, HostCall, TranscodeSession, TransferEnd, TransferFlags, TransferJob,
};

const PAUSE: TransferFlags = TransferFlags {
    cancel: false,
    pause: true,
};
const CANCEL: TransferFlags = TransferFlags {
    cancel: true,
    pause: false,
};
const NONE: TransferFlags = TransferFlags {
    cancel: false,
    pause: false,
};

fn light_with_client_session() -> TransferJob {
    TransferJob {
        transcode_session: Some(TranscodeSession {
            play_session_id: "session-client".to_owned(),
            device_id: "tentacle-dl-0000aaaa".to_owned(),
        }),
        ..job(OfflineVariant::Light, None)
    }
}

const STOP_CLIENT: &str = "https://tentacle.test/api/jellyfin/Videos/ActiveEncodings?deviceId=tentacle-dl-0000aaaa&playSessionId=session-client";

#[test]
fn a_pause_keeps_the_part_and_a_cancel_removes_it() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let paused = run.conclude(files.as_ref(), DriverOutcome::Paused { bytes_known: 2 }, PAUSE);
    assert_eq!(paused.end, TransferEnd::Paused { bytes_done: 4 });
    assert!(files.exists(PART));

    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    let canceled = run.conclude(files.as_ref(), DriverOutcome::Canceled, CANCEL);
    assert_eq!(canceled.end, TransferEnd::Canceled);
    assert!(!files.exists(PART) && !files.exists(FINAL));
}

#[test]
fn a_pause_with_no_part_on_disk_keeps_the_driver_count() {
    // iOS ne pose le `.part` qu'à la fin.
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    let paused = run.conclude(files.as_ref(), DriverOutcome::Paused { bytes_known: 6 }, PAUSE);
    assert_eq!(paused.end, TransferEnd::Paused { bytes_done: 6 });
}

#[test]
fn a_driver_that_throws_after_a_gesture_yields_that_gesture_not_a_failure() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    let paused = run.conclude(files.as_ref(), DriverOutcome::Threw, PAUSE);
    assert_eq!(paused.end, TransferEnd::Paused { bytes_done: 4 });
    assert!(!paused.unexpected);

    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    let canceled = run.conclude(files.as_ref(), DriverOutcome::Threw, CANCEL);
    assert_eq!(canceled.end, TransferEnd::Canceled);
    assert!(!files.exists(PART));
}

#[test]
fn without_a_gesture_the_same_exception_is_an_unexpected_failure_and_says_so() {
    let (files, _) = memory_volume();
    let (mut run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(10)));
    // Rien sur le disque : le dernier total connu du pilote sert.
    let _ = run.on_bytes(3, 10);
    let conclusion = run.conclude(files.as_ref(), DriverOutcome::Threw, NONE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Unexpected, 3));
    assert!(conclusion.unexpected);
}

#[test]
fn the_transcode_is_stopped_at_every_exit() {
    let exits = [
        (done(200), NONE),
        (done(500), NONE),
        (DriverOutcome::Paused { bytes_known: 0 }, PAUSE),
        (DriverOutcome::Canceled, CANCEL),
        (DriverOutcome::Threw, NONE),
        (DriverOutcome::Threw, PAUSE),
    ];
    for (outcome, flags) in exits {
        let (files, _) = memory_volume();
        let (run, _) = started(files.as_ref(), light_with_client_session());
        files.write_bytes(PART, b"film").expect("le pilote écrit");
        let conclusion = run.conclude(files.as_ref(), outcome, flags);
        assert_eq!(conclusion.calls.len(), 1, "{outcome:?}");
        assert_eq!(conclusion.calls[0].url, STOP_CLIENT, "{outcome:?}");
        assert_eq!(
            conclusion.calls[0].headers,
            [("X-Emby-Token".to_owned(), "jeton".to_owned())]
        );
    }
}

#[test]
fn response_headers_override_the_session_the_client_chose() {
    let (files, _) = memory_volume();
    let (mut run, _) = started(files.as_ref(), light_with_client_session());
    // Un seul des deux en-têtes : rien ne change.
    run.on_headers(Some("session-serveur"), None);
    run.on_headers(Some("session-serveur"), Some("tentacle-dl-1111bbbb"));
    let conclusion = run.conclude(files.as_ref(), DriverOutcome::Canceled, CANCEL);
    assert_eq!(
        conclusion.calls[0].url,
        "https://tentacle.test/api/jellyfin/Videos/ActiveEncodings?deviceId=tentacle-dl-1111bbbb&playSessionId=session-serveur"
    );
}

#[test]
fn without_a_transcode_session_nothing_is_stopped() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Light, None));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    assert!(run.conclude(files.as_ref(), done(200), NONE).calls.is_empty());
}

#[test]
fn the_server_preparation_is_released_on_arrival_or_cancel_never_on_a_pause_or_a_cut() {
    let release = HostCall {
        url: "https://tentacle.test/api/downloads/prepared/film?mediaSourceId=film-src&preset=p720".to_owned(),
        headers: vec![("Authorization".to_owned(), "Bearer jeton".to_owned())],
    };
    let prepared = || TransferJob {
        resumable: Some(true),
        release: Some(release.clone()),
        ..job(OfflineVariant::Light, None)
    };
    let cases = [
        (done(200), NONE, true),
        (DriverOutcome::Canceled, CANCEL, true),
        (DriverOutcome::Threw, CANCEL, true),
        (DriverOutcome::Paused { bytes_known: 4 }, PAUSE, false),
        (done(503), NONE, false),
        (DriverOutcome::Threw, NONE, false),
    ];
    for (outcome, flags, released) in cases {
        let (files, _) = memory_volume();
        let (run, _) = started(files.as_ref(), prepared());
        files.write_bytes(PART, b"film").expect("le pilote écrit");
        let conclusion = run.conclude(files.as_ref(), outcome, flags);
        assert_eq!(conclusion.calls.contains(&release), released, "{outcome:?}");
    }
}

#[test]
fn a_refused_rename_is_an_io_failure_that_keeps_the_bytes() {
    let (files, _) = memory_volume();
    let (run, _) = started(files.as_ref(), job(OfflineVariant::Original, Some(4)));
    files.write_bytes(PART, b"film").expect("le pilote écrit");
    files.fail_rename.set(true);
    let conclusion = run.conclude(files.as_ref(), done(200), NONE);
    assert_eq!(conclusion.end, TransferEnd::failed(FailureCode::Io, 4));
}

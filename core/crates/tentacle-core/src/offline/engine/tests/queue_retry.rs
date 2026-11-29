//! La file et ses relances (`queue.test.ts`, `retry.test.ts`).

use rusqlite::params;

use crate::offline::engine::queue::{
    count_queued, get_file, next_queued, normalize_on_engine_start, pending_bytes, requeue_system_pauses,
    running_file_ids, set_bytes_done, set_expected_size, set_paused_by_user, set_phase, set_status, suspend_queued,
    user_paused_file_ids,
};
use crate::offline::engine::retry::{
    RETRY_DELAYS_MS, clear_retry, count_awaiting_retry, next_retry_due_at, record_failure, requeue_due_retries,
    schedule_network_retry,
};
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::testing::{database, enqueue};

fn status(db: &rusqlite::Connection, file_id: i64) -> OfflineStatus {
    get_file(db, file_id)
        .expect("lecture")
        .expect("le fichier existe")
        .status
}

#[test]
fn the_queue_is_fifo_and_a_started_file_leaves_it() {
    let db = database();
    let first = enqueue(&db, "a", OfflineVariant::Original, "u1", 10);
    let second = enqueue(&db, "b", OfflineVariant::Original, "u1", 20);
    assert_eq!(next_queued(&db).expect("lecture").map(|file| file.id), Some(first));
    set_status(&db, first, OfflineStatus::Downloading, None, 30).expect("statut");
    assert_eq!(next_queued(&db).expect("lecture").map(|file| file.id), Some(second));
    assert_eq!(count_queued(&db).ok(), Some(1));
    assert_eq!(running_file_ids(&db).ok(), Some(vec![first, second]));
}

#[test]
fn an_empty_queue_and_an_unknown_file_yield_nothing() {
    let db = database();
    assert!(next_queued(&db).expect("lecture").is_none());
    assert!(get_file(&db, 404).expect("lecture").is_none());
}

#[test]
fn the_start_normalisation_respects_a_user_pause() {
    let db = database();
    let interrupted = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    let system = enqueue(&db, "b", OfflineVariant::Original, "u1", 2);
    let user = enqueue(&db, "c", OfflineVariant::Original, "u1", 3);
    set_status(&db, interrupted, OfflineStatus::Downloading, None, 5).expect("statut");
    set_status(&db, system, OfflineStatus::Paused, None, 5).expect("statut");
    set_status(&db, user, OfflineStatus::Paused, None, 5).expect("statut");
    set_paused_by_user(&db, user, true).expect("pause");
    normalize_on_engine_start(&db, 9).expect("normalisation");
    assert_eq!(status(&db, interrupted), OfflineStatus::Queued);
    assert_eq!(status(&db, system), OfflineStatus::Queued);
    assert_eq!(status(&db, user), OfflineStatus::Paused);
    assert_eq!(user_paused_file_ids(&db).ok(), Some(vec![user]));
}

#[test]
fn requeueing_system_pauses_never_touches_a_running_transfer() {
    // Moteur vivant : un transfert qui écrit ne doit pas être lancé deux fois.
    let db = database();
    let running = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    let waiting = enqueue(&db, "b", OfflineVariant::Original, "u1", 2);
    set_status(&db, running, OfflineStatus::Downloading, None, 5).expect("statut");
    assert_eq!(suspend_queued(&db, 6).ok(), Some(1));
    assert_eq!(status(&db, waiting), OfflineStatus::Paused);
    assert_eq!(requeue_system_pauses(&db, 7).ok(), Some(1));
    assert_eq!(status(&db, running), OfflineStatus::Downloading);
    assert_eq!(status(&db, waiting), OfflineStatus::Queued);
}

#[test]
fn pending_bytes_subtract_what_is_received_and_ignore_finished_files() {
    let db = database();
    let first = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    let second = enqueue(&db, "b", OfflineVariant::Original, "u1", 2);
    set_expected_size(&db, first, 1_000, 3).expect("taille");
    set_bytes_done(&db, first, 400, 3).expect("octets");
    set_expected_size(&db, second, 500, 3).expect("taille");
    // Plus reçu qu'attendu (une estimation trop basse) : jamais négatif.
    set_bytes_done(&db, second, 900, 3).expect("octets");
    assert_eq!(pending_bytes(&db).ok(), Some(600));
    set_status(&db, first, OfflineStatus::Complete, None, 4).expect("statut");
    assert_eq!(pending_bytes(&db).ok(), Some(0));
}

#[test]
fn the_three_retries_space_out_then_nothing_is_scheduled() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    for (attempt, delay) in RETRY_DELAYS_MS.iter().enumerate() {
        let now = 1_000 * i64::try_from(attempt + 1).expect("petit");
        assert_eq!(record_failure(&db, file, "io", &RETRY_DELAYS_MS, now).ok(), Some(true));
        let row = get_file(&db, file).expect("lecture").expect("présent");
        assert_eq!(row.next_retry_at, Some(now + delay));
        assert_eq!(row.last_error_at, Some(now));
    }
    // La quatrième erreur ne programme plus rien.
    assert_eq!(
        record_failure(&db, file, "io", &RETRY_DELAYS_MS, 9_000).ok(),
        Some(false)
    );
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!((row.retry_count, row.next_retry_at), (4, None));
}

#[test]
fn a_full_disk_or_a_failed_integrity_check_is_never_rescheduled() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    for code in ["disk-full", "integrity", "unavailable", "audio", "network"] {
        assert_eq!(
            record_failure(&db, file, code, &RETRY_DELAYS_MS, 10).ok(),
            Some(false),
            "{code}"
        );
    }
    // Le banc d'essai (aucune échelle) : on compte quand même.
    assert_eq!(record_failure(&db, file, "io", &[], 10).ok(), Some(false));
    assert_eq!(get_file(&db, file).expect("lecture").expect("présent").retry_count, 6);
    assert_eq!(record_failure(&db, 404, "io", &RETRY_DELAYS_MS, 10).ok(), Some(false));
}

#[test]
fn a_due_retry_goes_back_to_the_queue_without_losing_its_phase() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Light, "u1", 1);
    set_status(&db, file, OfflineStatus::Error, Some("finalize"), 2).expect("statut");
    set_phase(&db, file, Some("finalize"), 2).expect("phase");
    record_failure(&db, file, "finalize", &RETRY_DELAYS_MS, 100).expect("échec compté");
    assert_eq!(requeue_due_retries(&db, 5_099).ok(), Some(0));
    assert_eq!(count_awaiting_retry(&db).ok(), Some(1));
    assert_eq!(requeue_due_retries(&db, 5_100).ok(), Some(1));
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(
        (row.status, row.error_code, row.next_retry_at),
        (OfflineStatus::Queued, None, None)
    );
    assert_eq!(row.phase.as_deref(), Some("finalize"));
}

#[test]
fn the_next_due_date_is_the_nearest_among_waiting_lines_and_user_pauses_never_count() {
    let db = database();
    let error = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    let cut = enqueue(&db, "b", OfflineVariant::Original, "u1", 2);
    let user = enqueue(&db, "c", OfflineVariant::Original, "u1", 3);
    assert_eq!(next_retry_due_at(&db).ok(), Some(None));
    set_status(&db, error, OfflineStatus::Error, Some("io"), 5).expect("statut");
    record_failure(&db, error, "io", &RETRY_DELAYS_MS, 1_000).expect("échec compté");
    // Une coupure réseau : pause SYSTÈME datée, sans consommer de tentative.
    set_status(&db, cut, OfflineStatus::Paused, None, 5).expect("statut");
    schedule_network_retry(&db, cut, Some(3_000), 1_000).expect("relance datée");
    assert_eq!(get_file(&db, cut).expect("lecture").expect("présent").retry_count, 0);
    // Une pause de l'utilisateur, même datée par accident, n'est jamais relancée.
    set_status(&db, user, OfflineStatus::Paused, None, 5).expect("statut");
    set_paused_by_user(&db, user, true).expect("pause");
    db.execute("UPDATE files SET next_retry_at = 10 WHERE id = ?", params![user])
        .expect("écriture directe");
    assert_eq!(next_retry_due_at(&db).ok(), Some(Some(3_000)));
    assert_eq!(count_awaiting_retry(&db).ok(), Some(2));
    assert_eq!(requeue_due_retries(&db, 10_000).ok(), Some(2));
    assert_eq!(status(&db, user), OfflineStatus::Paused);
}

#[test]
fn clear_retry_leaves_the_status_alone() {
    let db = database();
    let file = enqueue(&db, "a", OfflineVariant::Original, "u1", 1);
    set_status(&db, file, OfflineStatus::Error, Some("io"), 2).expect("statut");
    record_failure(&db, file, "io", &RETRY_DELAYS_MS, 100).expect("échec compté");
    clear_retry(&db, file).expect("remise à zéro");
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(
        (row.status, row.retry_count, row.next_retry_at),
        (OfflineStatus::Error, 0, None)
    );
}

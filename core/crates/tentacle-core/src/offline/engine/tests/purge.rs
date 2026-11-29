//! L'auto-suppression différée (`purge.test.ts`).
//!
//! La garde anti-suppression est ce qui empêche un film de disparaître sous
//! les yeux de celui qui le re-regarde — et elle ne se déclenche jamais dans
//! un usage normal, donc elle ne se voit qu'ici.

use std::rc::Rc;

use rusqlite::{Connection, params};

use super::local_kit::{REL, claim, count_rows, set_auto_delete, spec, write_media};
use crate::offline::engine::files::{FileStore, Volume};
use crate::offline::engine::local_playback::set_playback_state;
use crate::offline::engine::purge::{purge_due_claims, schedule_on_played};
use crate::offline::engine::testing::{MemoryFiles, database, memory_volume};

const MEDIA: &str = "/racine/media/item1/original-ms1.mkv";
/// t = 1 000 s, en millisecondes.
const WATCHED_AT: i64 = 1_000_000;

/// Un Original sur le disque, gardé par `u` avec l'auto-suppression (`prepare`).
fn prepare() -> (Connection, Rc<MemoryFiles>, Volume, i64) {
    let (files, volume) = memory_volume();
    write_media(&files, REL, "data");
    let db = database();
    let mut watched = spec();
    watched.auto_delete_after_watch = true;
    let file = claim(&db, &watched);
    (db, files, volume, file)
}

/// Marque vu et pose l'échéance, comme le fait l'enregistrement de progression.
fn mark_watched_and_schedule(db: &Connection, file: i64, delay_minutes: i64) {
    set_auto_delete(db, "u", file, true, delay_minutes, WATCHED_AT);
    set_playback_state(db, "u", "item1", 9_000, true, false, WATCHED_AT).expect("progression");
    schedule_on_played(db, "u", "item1", WATCHED_AT).expect("échéance");
}

/// L'échéance d'un compte, en secondes.
fn deadline(db: &Connection, user: &str) -> Option<i64> {
    db.query_row(
        "SELECT delete_scheduled_at FROM claims WHERE jellyfin_user_id = ?",
        params![user],
        |row| row.get(0),
    )
    .expect("lecture")
}

#[test]
fn becoming_seen_schedules_with_the_delay() {
    let (db, _, _, file) = prepare();
    set_auto_delete(&db, "u", file, true, 30, WATCHED_AT);
    set_playback_state(&db, "u", "item1", 9_000, true, false, WATCHED_AT).expect("progression");

    schedule_on_played(&db, "u", "item1", WATCHED_AT).expect("échéance");

    assert_eq!(deadline(&db, "u"), Some(1_000 + 30 * 60));
}

#[test]
fn an_unseen_item_is_not_scheduled() {
    let (db, _, _, file) = prepare();
    set_auto_delete(&db, "u", file, true, 30, WATCHED_AT);

    schedule_on_played(&db, "u", "item1", WATCHED_AT).expect("échéance");
    assert_eq!(deadline(&db, "u"), None);

    // Une progression qui n'est pas « vu » ne planifie pas davantage.
    set_playback_state(&db, "u", "item1", 500, false, false, WATCHED_AT).expect("progression");
    schedule_on_played(&db, "u", "item1", WATCHED_AT).expect("échéance");
    assert_eq!(deadline(&db, "u"), None);
}

#[test]
fn a_deadline_already_set_is_never_pushed_back() {
    let (db, _, _, file) = prepare();
    mark_watched_and_schedule(&db, file, 30);

    // Un second passage « vu », bien plus tard.
    schedule_on_played(&db, "u", "item1", WATCHED_AT + 5_000_000).expect("échéance");

    assert_eq!(deadline(&db, "u"), Some(1_000 + 30 * 60));
}

#[test]
fn only_the_claim_that_asked_for_it_of_that_account_and_title_is_scheduled() {
    let (db, _, _, _) = prepare();
    // Le même fichier pour un autre compte, sans auto-suppression ; un autre titre du même compte.
    let mut other = spec();
    other.user_id = "autre".to_owned();
    claim(&db, &other);
    let mut elsewhere = spec();
    elsewhere.identity.item_id = "item2".to_owned();
    elsewhere.rel_path = "media/item2/original-ms1.mkv".to_owned();
    elsewhere.auto_delete_after_watch = true;
    let second = claim(&db, &elsewhere);
    set_playback_state(&db, "u", "item1", 9_000, true, false, WATCHED_AT).expect("progression");
    set_playback_state(&db, "autre", "item1", 9_000, true, false, WATCHED_AT).expect("progression");

    // 1 000 999 ms : la seconde entamée ne compte pas (`floor`).
    schedule_on_played(&db, "u", "item1", WATCHED_AT + 999).expect("échéance");
    schedule_on_played(&db, "autre", "item1", WATCHED_AT).expect("échéance");

    assert_eq!(deadline(&db, "autre"), None);
    let mine: Vec<(i64, Option<i64>)> = db
        .prepare("SELECT file_id, delete_scheduled_at FROM claims WHERE jellyfin_user_id = 'u' ORDER BY file_id")
        .expect("requête")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("lecture")
        .collect::<Result<_, _>>()
        .expect("lignes");
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[0].1, Some(1_000));
    assert_eq!(mine[1], (second, None));
}

#[test]
fn a_past_deadline_is_purged() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);

    // Bien après l'échéance : le battement n'est plus frais.
    let purges = purge_due_claims(&db, &volume, WATCHED_AT + 10 * 60_000, None, None).expect("purge");

    assert_eq!(purges, 1);
    assert_eq!(count_rows(&db, "claims"), 0);
    assert_eq!(count_rows(&db, "files"), 0);
    assert!(!files.exists(MEDIA));
}

#[test]
fn a_deadline_to_come_is_not_purged() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 60);

    assert_eq!(
        purge_due_claims(&db, &volume, WATCHED_AT + 60_000, None, None).ok(),
        Some(0)
    );
    assert_eq!(count_rows(&db, "claims"), 1);
    assert!(files.exists(MEDIA));
    // À la seconde de l'échéance, elle est due (`<=`) ; une milliseconde avant, pas encore.
    let due_ms = (1_000 + 60 * 60) * 1_000;
    assert_eq!(purge_due_claims(&db, &volume, due_ms - 1, None, None).ok(), Some(0));
    assert_eq!(purge_due_claims(&db, &volume, due_ms, None, None).ok(), Some(1));
}

#[test]
fn an_item_being_rewatched_is_skipped() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);
    // Battement frais : quelqu'un le regarde en ce moment.
    let now = WATCHED_AT + 10 * 60_000;
    set_playback_state(&db, "u", "item1", 500, false, false, now - 10_000).expect("progression");

    assert_eq!(purge_due_claims(&db, &volume, now, None, None).ok(), Some(0));
    assert!(files.exists(MEDIA));
    assert_eq!(count_rows(&db, "claims"), 1);
}

#[test]
fn the_playback_window_is_sixty_seconds_strict() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);

    // 59 999 ms après le dernier battement : encore en lecture ; à 60 000, plus.
    assert_eq!(
        purge_due_claims(&db, &volume, WATCHED_AT + 59_999, None, None).ok(),
        Some(0)
    );
    assert!(files.exists(MEDIA));
    assert_eq!(
        purge_due_claims(&db, &volume, WATCHED_AT + 60_000, None, None).ok(),
        Some(1)
    );
    assert!(!files.exists(MEDIA));
}

#[test]
fn the_item_that_just_ended_is_exempt_from_the_guard() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);
    let now = WATCHED_AT + 1_000;
    // Battement tout frais — c'est le lecteur qui se démonte.
    set_playback_state(&db, "u", "item1", 9_000, true, false, now).expect("progression");

    // Un autre titre exempté ne lève pas la garde de celui-ci.
    assert_eq!(purge_due_claims(&db, &volume, now, Some("item2"), None).ok(), Some(0));
    // Sans l'exemption, le délai « immédiatement » ne s'appliquerait jamais.
    assert_eq!(purge_due_claims(&db, &volume, now, Some("item1"), None).ok(), Some(1));
    assert!(!files.exists(MEDIA));
}

#[test]
fn a_file_claimed_by_two_accounts_survives_the_first_pass() {
    let (files, volume) = memory_volume();
    write_media(&files, REL, "data");
    let db = database();
    let mut first = spec();
    first.user_id = "userA".to_owned();
    first.auto_delete_after_watch = true;
    let file = claim(&db, &first);
    let mut second = spec();
    second.user_id = "userB".to_owned();
    claim(&db, &second);
    set_auto_delete(&db, "userA", file, true, 0, WATCHED_AT);
    set_playback_state(&db, "userA", "item1", 9_000, true, false, WATCHED_AT).expect("progression");
    schedule_on_played(&db, "userA", "item1", WATCHED_AT).expect("échéance");

    assert_eq!(
        purge_due_claims(&db, &volume, WATCHED_AT + 10 * 60_000, None, None).ok(),
        Some(1)
    );
    // Le claim de userA est parti, le fichier reste pour userB.
    assert_eq!(count_rows(&db, "claims"), 1);
    assert_eq!(deadline(&db, "userB"), None);
    assert!(files.exists(MEDIA));
}

#[test]
fn without_a_deadline_there_is_nothing_to_purge() {
    let (db, files, volume, _) = prepare();
    assert_eq!(
        purge_due_claims(&db, &volume, WATCHED_AT + 10 * 60_000, None, None).ok(),
        Some(0)
    );
    assert!(files.exists(MEDIA));
}

#[test]
fn the_title_being_played_is_spared_even_with_a_stale_heartbeat_the_next_pass_is_not() {
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);
    // Dix minutes plus tard : l'échéance est passée et le battement de lecture
    // est périmé (application restée derrière) — seule la protection tient.
    let later = WATCHED_AT + 10 * 60_000;

    assert_eq!(purge_due_claims(&db, &volume, later, None, Some("item1")).ok(), Some(0));
    assert!(files.exists(MEDIA));
    // La protection l'emporte même sur l'exemption du titre qui se termine.
    assert_eq!(
        purge_due_claims(&db, &volume, later, Some("item1"), Some("item1")).ok(),
        Some(0)
    );

    assert_eq!(purge_due_claims(&db, &volume, later, None, None).ok(), Some(1));
    assert!(!files.exists(MEDIA));
}

#[test]
fn a_disk_refusal_is_not_counted_and_does_not_stop_the_pass() {
    // Deux titres dus ; le disque refuse toute suppression. Comme dans le
    // TypeScript, le refus est avalé : rien n'est compté, la passe continue —
    // et l'index, déjà à jour, ne promet plus ces fichiers.
    let (db, files, volume, file) = prepare();
    mark_watched_and_schedule(&db, file, 0);
    let mut elsewhere = spec();
    elsewhere.identity.item_id = "item2".to_owned();
    elsewhere.rel_path = "media/item2/original-ms1.mkv".to_owned();
    elsewhere.auto_delete_after_watch = true;
    claim(&db, &elsewhere);
    write_media(&files, "media/item2/original-ms1.mkv", "data");
    set_playback_state(&db, "u", "item2", 9_000, true, false, WATCHED_AT).expect("progression");
    schedule_on_played(&db, "u", "item2", WATCHED_AT).expect("échéance");
    files.fail_remove.set(true);

    let purges = purge_due_claims(&db, &volume, WATCHED_AT + 10 * 60_000, None, None).expect("purge");

    assert_eq!(purges, 0);
    assert_eq!(count_rows(&db, "claims"), 0);
    assert!(files.exists(MEDIA) && files.exists("/racine/media/item2/original-ms1.mkv"));
}

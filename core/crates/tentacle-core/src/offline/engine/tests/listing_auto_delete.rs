//! L'auto-suppression différée (`listing.test.ts`, « auto-suppression
//! differee ») : le REBASE de l'échéance se mesurerait en heures à l'écran.

use rusqlite::Connection;

use super::kit::{claim, mark_watched, one_claim, spec_of};
use crate::offline::engine::listing::{list_for_user, set_auto_delete};
use crate::offline::engine::testing::database;

/// Bascule, délai (minutes) et échéance (epoch SECONDES) du claim de `user_id`.
fn auto_delete(db: &Connection, user_id: &str) -> (bool, i64, Option<i64>) {
    let entry = list_for_user(db, user_id)
        .expect("la liste")
        .into_iter()
        .next()
        .expect("une entrée");
    (
        entry.auto_delete_after_watch,
        entry.auto_delete_delay_minutes,
        entry.delete_scheduled_at,
    )
}

fn set(db: &Connection, file_id: i64, enabled: bool, delay_minutes: i64, now_ms: i64) {
    set_auto_delete(db, "u", file_id, enabled, delay_minutes, now_ms).expect("la bascule");
}

#[test]
fn turning_it_off_resets_everything() {
    let db = database();
    let file_id = one_claim(&db);
    mark_watched(&db, "u", "item1");
    set(&db, file_id, true, 60, 1_000_000);
    assert_eq!(auto_delete(&db, "u"), (true, 60, Some(1_000 + 60 * 60)));

    set(&db, file_id, false, 0, 2_000_000);
    assert_eq!(auto_delete(&db, "u"), (false, 0, None));
    // Coupé, le délai demandé ne compte pas.
    set(&db, file_id, false, 45, 2_000_000);
    assert_eq!(auto_delete(&db, "u"), (false, 0, None));
}

#[test]
fn turning_it_on_for_an_unwatched_title_schedules_nothing() {
    let db = database();
    let file_id = one_claim(&db);
    set(&db, file_id, true, 30, 1_000_000);
    assert_eq!(auto_delete(&db, "u"), (true, 30, None));
    // Une progression sans « vu » n'y change rien.
    db.execute(
        "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at)
         VALUES ('u', 'item1', 500, 0, 1)",
        [],
    )
    .expect("la progression");
    set(&db, file_id, true, 30, 1_000_000);
    assert_eq!(auto_delete(&db, "u"), (true, 30, None));
}

#[test]
fn turning_it_on_for_a_watched_title_schedules_from_now() {
    let db = database();
    let file_id = one_claim(&db);
    mark_watched(&db, "u", "item1");
    set(&db, file_id, true, 30, 1_000_000);
    // Jamais de suppression surprise pour avoir coché une case après coup.
    assert_eq!(auto_delete(&db, "u"), (true, 30, Some(1_000 + 30 * 60)));
}

#[test]
fn now_is_floored_to_the_second() {
    let db = database();
    let file_id = one_claim(&db);
    mark_watched(&db, "u", "item1");
    set(&db, file_id, true, 0, 1_000_999);
    assert_eq!(auto_delete(&db, "u"), (true, 0, Some(1_000)));
}

#[test]
fn changing_the_delay_rebases_on_the_moment_it_was_watched() {
    let db = database();
    let file_id = one_claim(&db);
    mark_watched(&db, "u", "item1");
    set(&db, file_id, true, 30, 1_000_000); // vu à t = 1000 s

    // Bien plus tard, le délai passe à 60 min : l'échéance reste ancrée au
    // visionnage, elle ne repart pas de maintenant.
    set(&db, file_id, true, 60, 9_000_000);
    assert_eq!(auto_delete(&db, "u"), (true, 60, Some(1_000 + 60 * 60)));
    // Et se raccourcit de même.
    set(&db, file_id, true, 5, 9_500_000);
    assert_eq!(auto_delete(&db, "u"), (true, 5, Some(1_000 + 5 * 60)));
}

#[test]
fn a_negative_delay_is_brought_back_to_zero() {
    let db = database();
    let file_id = one_claim(&db);
    mark_watched(&db, "u", "item1");
    set(&db, file_id, true, -5, 1_000_000);
    assert_eq!(auto_delete(&db, "u"), (true, 0, Some(1_000)));
}

#[test]
fn an_unknown_claim_is_ignored_without_failing() {
    let db = database();
    assert!(set_auto_delete(&db, "u", 999, true, 30, 1_000_000).is_ok());
    assert!(set_auto_delete(&db, "u", 999, false, 0, 1_000_000).is_ok());
    // Le claim d'un AUTRE compte sur le même fichier n'est pas touché.
    let file_id = claim(&db, &spec_of("userA")).file_id;
    claim(&db, &spec_of("userB"));
    mark_watched(&db, "userA", "item1");
    set_auto_delete(&db, "userA", file_id, true, 30, 1_000_000).expect("la bascule");
    assert_eq!(auto_delete(&db, "userA"), (true, 30, Some(1_000 + 30 * 60)));
    assert_eq!(auto_delete(&db, "userB"), (false, 0, None));
}

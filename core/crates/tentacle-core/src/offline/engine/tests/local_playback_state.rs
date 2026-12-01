//! La progression locale, la file de resynchronisation et le recommencement
//! d'un titre vu (`playback.test.ts`, « progression et resynchronisation » et
//! « recommencer un item vu »).

use rusqlite::{Connection, OptionalExtension, params};

use super::local_kit::{claim, count_rows, spec};
use crate::offline::engine::local_playback::{
    OfflinePendingReport, mark_item_synced, pending_reports, restart_playback, set_playback_state,
};
use crate::offline::engine::testing::database;

/// `(position_ticks, played, updated_at)` de la progression d'un compte.
fn state(db: &Connection, user: &str, item: &str) -> Option<(i64, i64, i64)> {
    db.query_row(
        "SELECT position_ticks, played, updated_at FROM playback_state
         WHERE jellyfin_user_id = ? AND item_id = ?",
        params![user, item],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()
    .expect("lecture")
}

#[test]
fn offline_every_state_joins_the_queue() {
    let db = database();
    set_playback_state(&db, "u", "item1", 1_000, false, true, 2_000).expect("progression");
    set_playback_state(&db, "u", "item1", 9_000, true, true, 3_000).expect("progression");

    let queued: i64 = db
        .query_row("SELECT COUNT(*) FROM report_queue WHERE synced = 0", [], |row| {
            row.get(0)
        })
        .expect("compte");
    assert_eq!(queued, 2);
    // Chaque rapport porte ce qui a été dit, à l'heure où ce fut dit.
    let mut statement = db
        .prepare(
            "SELECT jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc, synced
             FROM report_queue ORDER BY id",
        )
        .expect("requête");
    let rows: Vec<(String, String, i64, i64, i64, i64)> = statement
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        })
        .expect("lecture")
        .collect::<Result<_, _>>()
        .expect("lignes");
    assert_eq!(
        rows,
        [
            ("u".to_owned(), "item1".to_owned(), 1_000, 0, 2_000, 0),
            ("u".to_owned(), "item1".to_owned(), 9_000, 1, 3_000, 0),
        ]
    );
}

#[test]
fn seen_never_goes_back_down() {
    let db = database();
    set_playback_state(&db, "u", "item1", 9_000, true, false, 3_000).expect("progression");
    // Relecture depuis le début : la position recule, le fait d'avoir vu non.
    set_playback_state(&db, "u", "item1", 100, false, false, 4_000).expect("progression");

    assert_eq!(state(&db, "u", "item1"), Some((100, 1, 4_000)));
    assert_eq!(count_rows(&db, "playback_state"), 1);
}

#[test]
fn a_position_in_jellyfin_ticks_is_kept_as_is() {
    // Trois heures de film : 108 000 000 000 ticks — bien au-delà de 32 bits.
    let db = database();
    set_playback_state(&db, "u", "item1", 108_000_000_000, false, true, 1_762_950_000_000).expect("progression");

    assert_eq!(state(&db, "u", "item1"), Some((108_000_000_000, 0, 1_762_950_000_000)));
    let pending = pending_reports(&db, "u").expect("lecture");
    assert_eq!(pending[0].position_ticks, 108_000_000_000);
    assert_eq!(pending[0].occurred_at_utc, 1_762_950_000_000);
}

#[test]
fn the_drain_deduplicates_by_item_and_marks_the_history() {
    let db = database();
    set_playback_state(&db, "u", "item1", 1_000, false, true, 2_000).expect("progression");
    set_playback_state(&db, "u", "item1", 9_000, true, true, 3_000).expect("progression");
    set_playback_state(&db, "u", "item2", 4_000, false, true, 4_000).expect("progression");
    set_playback_state(&db, "autre", "item1", 7_000, false, true, 5_000).expect("progression");

    let pending = pending_reports(&db, "u").expect("lecture");

    assert_eq!(pending.len(), 2); // un seul rapport par titre, cloisonné
    let item1 = pending
        .iter()
        .find(|report| report.item_id == "item1")
        .expect("le rapport de item1");
    assert_eq!(item1.position_ticks, 9_000); // le plus récent gagne
    assert!(item1.played);
    assert_eq!(item1.occurred_at_utc, 3_000);
    // Du plus ancien au plus récent.
    let order: Vec<&str> = pending.iter().map(|report| report.item_id.as_str()).collect();
    assert_eq!(order, ["item1", "item2"]);

    mark_item_synced(&db, "u", "item1", item1.id).expect("marquage");

    let rest = pending_reports(&db, "u").expect("lecture");
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].item_id, "item2");
    // Le compte « autre » n'est pas touché.
    assert_eq!(pending_reports(&db, "autre").expect("lecture").len(), 1);
    // L'historique de item1 est marqué en entier, rien n'est supprimé.
    let synced: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM report_queue WHERE synced = 1 AND item_id = 'item1'",
            [],
            |row| row.get(0),
        )
        .expect("compte");
    assert_eq!(synced, 2);
    assert_eq!(count_rows(&db, "report_queue"), 4);
}

#[test]
fn a_report_born_after_the_drain_stays_pending() {
    // Le marquage s'arrête à l'identifiant drainé : ce qui est né pendant l'envoi repart au tour suivant.
    let db = database();
    set_playback_state(&db, "u", "item1", 1_000, false, true, 2_000).expect("progression");
    let drained = pending_reports(&db, "u").expect("lecture");
    set_playback_state(&db, "u", "item1", 2_000, false, true, 3_000).expect("progression");

    mark_item_synced(&db, "u", "item1", drained[0].id).expect("marquage");

    let rest = pending_reports(&db, "u").expect("lecture");
    assert_eq!(rest.len(), 1);
    assert_eq!((rest[0].position_ticks, rest[0].occurred_at_utc), (2_000, 3_000));
    assert!(rest[0].id > drained[0].id);
}

#[test]
fn an_online_playback_does_not_feed_the_queue() {
    let db = database();
    set_playback_state(&db, "u", "item1", 1_000, false, false, 2_000).expect("progression");
    assert_eq!(pending_reports(&db, "u").expect("lecture"), Vec::new());
    assert_eq!(count_rows(&db, "report_queue"), 0);
}

#[test]
fn a_pending_report_crosses_the_door_under_its_typescript_names() {
    let report = OfflinePendingReport {
        id: 7,
        item_id: "item1".to_owned(),
        position_ticks: 9_000,
        played: true,
        unplayed: false,
        occurred_at_utc: 3_000,
    };
    assert_eq!(
        serde_json::to_value(report).expect("sérialisable"),
        serde_json::json!({
            "id": 7, "itemId": "item1", "positionTicks": 9000, "played": true, "unplayed": false,
            "occurredAtUtc": 3000,
        })
    );
}

// Sans cette voie explicite, revoir un épisode en deux fois serait impossible :
// `played` ne redescend jamais par `set_playback_state`, et la reprise ignore
// la position d'un titre vu — on repartirait de zéro à CHAQUE ouverture.

#[test]
fn restarting_resets_the_progress() {
    let db = database();
    set_playback_state(&db, "u", "item1", 9_000, true, false, 2_000).expect("progression");

    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");

    assert_eq!(state(&db, "u", "item1"), Some((0, 0, 5_000)));
}

#[test]
fn restarting_lifts_the_deletion_deadline() {
    // Elle avait été posée parce que le titre était vu : la laisser ferait
    // disparaître le fichier au milieu du re-visionnage.
    let db = database();
    let mut watched = spec();
    watched.auto_delete_after_watch = true;
    let file = claim(&db, &watched);
    db.execute("UPDATE claims SET delete_scheduled_at = 42 WHERE file_id = ?", [file])
        .expect("échéance");
    set_playback_state(&db, "u", "item1", 9_000, true, false, 2_000).expect("progression");

    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");

    let deadline: Option<i64> = db
        .query_row(
            "SELECT delete_scheduled_at FROM claims WHERE file_id = ?",
            [file],
            |row| row.get(0),
        )
        .expect("lecture");
    assert_eq!(deadline, None);
}

#[test]
fn restarting_leaves_the_deadline_of_another_account_and_of_another_title() {
    let db = database();
    let mut mine = spec();
    mine.auto_delete_after_watch = true;
    let file = claim(&db, &mine);
    let mut theirs = mine.clone();
    theirs.user_id = "autre".to_owned();
    claim(&db, &theirs);
    let mut elsewhere = mine.clone();
    elsewhere.identity.item_id = "item2".to_owned();
    elsewhere.rel_path = "media/item2/original-ms1.mkv".to_owned();
    let other_file = claim(&db, &elsewhere);
    db.execute("UPDATE claims SET delete_scheduled_at = 42", [])
        .expect("échéances");

    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");

    let deadline = |user: &str, file: i64| -> Option<i64> {
        db.query_row(
            "SELECT delete_scheduled_at FROM claims WHERE jellyfin_user_id = ? AND file_id = ?",
            params![user, file],
            |row| row.get(0),
        )
        .expect("lecture")
    };
    assert_eq!(deadline("u", file), None);
    assert_eq!(deadline("autre", file), Some(42));
    assert_eq!(deadline("u", other_file), Some(42));
}

#[test]
fn restarting_does_not_feed_the_sync_queue() {
    // Jellyfin ne dé-marque pas un épisode parce qu'on le relance.
    let db = database();
    set_playback_state(&db, "u", "item1", 9_000, true, true, 2_000).expect("progression");
    let before = pending_reports(&db, "u").expect("lecture");

    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");

    assert_eq!(pending_reports(&db, "u").expect("lecture"), before);
    assert_eq!(count_rows(&db, "report_queue"), 1);
}

#[test]
fn restarting_does_not_touch_the_same_item_of_another_account() {
    let db = database();
    set_playback_state(&db, "u", "item1", 9_000, true, false, 2_000).expect("progression");
    set_playback_state(&db, "autre", "item1", 8_000, true, false, 2_000).expect("progression");

    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");

    assert_eq!(state(&db, "autre", "item1"), Some((8_000, 1, 2_000)));
}

#[test]
fn restarting_creates_nothing_for_an_item_never_played() {
    let db = database();
    restart_playback(&db, "u", "item1", 5_000).expect("recommencer");
    assert_eq!(count_rows(&db, "playback_state"), 0);
}

/// « Non vu » explicite (J-5) : la file le garde, et une reprise partielle qui suit en HÉRITE (le
/// drain ne garde que le dernier rapport d'un titre) ; « vu » efface l'héritage.
#[test]
fn an_explicit_unplayed_survives_a_partial_playback_and_watched_clears_it() {
    use crate::offline::engine::report_queue::mark_unplayed;
    let db = database();
    set_playback_state(&db, "u", "e1", 0, true, true, 1_000).expect("vu");
    mark_unplayed(&db, "u", "e1", 2_000).expect("non vu");
    assert_eq!(
        state(&db, "u", "e1").map(|(position, played, _)| (position, played)),
        Some((0, 0))
    );
    let last = |db: &Connection| pending_reports(db, "u").expect("lecture").pop().expect("un rapport");
    assert!(last(&db).unplayed && !last(&db).played);
    set_playback_state(&db, "u", "e1", 7_000, false, true, 3_000).expect("reprise partielle");
    let partial = last(&db);
    assert_eq!((partial.position_ticks, partial.unplayed), (7_000, true));
    set_playback_state(&db, "u", "e1", 0, true, true, 4_000).expect("fini");
    let finished = last(&db);
    assert!(finished.played && !finished.unplayed);
    // Un titre jamais lu sur l'appareil : la ligne naît « non vue ».
    mark_unplayed(&db, "u", "neuf", 5_000).expect("non vu");
    assert_eq!(state(&db, "u", "neuf").map(|(_, played, _)| played), Some(0));
}

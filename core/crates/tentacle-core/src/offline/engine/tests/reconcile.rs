//! Le rapprochement de l'état de visionnage (`reconcile.test.ts`) : le
//! dernier écrivain gagne, par date.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};

use super::local_kit::{claim, count_rows, light_spec, set_auto_delete, spec};
use crate::offline::engine::local_playback::{mark_item_synced, pending_reports, set_playback_state};
use crate::offline::engine::queue::set_status;
use crate::offline::engine::reconcile::{
    OfflineServerUserData, apply_server_user_data, complete_item_ids, prune_report_queue, reconcile_playback,
};
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::engine::testing::database;

const NOW: i64 = 2_000_000;

/// `(position, vu, écrit à)` d'un titre, tous comptes confondus (le `local` du TypeScript).
fn local(db: &Connection, item: &str) -> Option<(i64, bool, i64)> {
    db.query_row(
        "SELECT position_ticks, played, updated_at FROM playback_state WHERE item_id = ?",
        params![item],
        |row| Ok((row.get(0)?, row.get::<_, i64>(1)? != 0, row.get(2)?)),
    )
    .optional()
    .expect("lecture")
}

fn entry(item: &str, played: bool, position: f64, last_played_at_ms: Option<f64>) -> OfflineServerUserData {
    OfflineServerUserData {
        item_id: item.to_owned(),
        played,
        position_ticks: position,
        last_played_at_ms,
    }
}

/// Applique UNE entrée pour `u`, sans rapport en attente ; rend les titres modifiés.
fn apply(db: &Connection, entry: OfflineServerUserData, now_ms: i64) -> Vec<String> {
    apply_server_user_data(db, "u", &[entry], now_ms, &HashSet::new()).expect("rapprochement")
}

#[test]
fn a_more_recent_server_state_is_applied_position_and_seen_included() {
    let db = database();
    set_playback_state(&db, "u", "item1", 100, false, false, 1_000).expect("progression");

    let changed = apply(&db, entry("item1", false, 900.0, Some(5_000.0)), NOW);

    assert_eq!(changed, ["item1"]);
    assert_eq!(local(&db, "item1"), Some((900, false, 5_000)));
    // Un « vu » plus récent encore : la position retombe à zéro, comme chez Jellyfin.
    assert_eq!(apply(&db, entry("item1", true, 700.0, Some(6_000.0)), NOW), ["item1"]);
    assert_eq!(local(&db, "item1"), Some((0, true, 6_000)));
}

#[test]
fn an_older_or_undated_server_state_is_ignored() {
    let db = database();
    set_playback_state(&db, "u", "item1", 100, false, false, 9_000).expect("progression");

    assert!(apply(&db, entry("item1", true, 0.0, Some(5_000.0)), NOW).is_empty());
    assert!(apply(&db, entry("item1", false, 300.0, None), NOW).is_empty());
    // À date ÉGALE, le local garde la main (`>` strict).
    assert!(apply(&db, entry("item1", true, 0.0, Some(9_000.0)), NOW).is_empty());
    assert_eq!(local(&db, "item1"), Some((100, false, 9_000)));
}

#[test]
fn a_more_recent_state_that_changes_nothing_is_not_written() {
    let db = database();
    set_playback_state(&db, "u", "item1", 100, false, false, 1_000).expect("progression");

    // Même position, même « vu » : ni écriture (la date locale reste), ni titre rendu.
    assert!(apply(&db, entry("item1", false, 100.0, Some(5_000.0)), NOW).is_empty());
    assert_eq!(local(&db, "item1"), Some((100, false, 1_000)));
}

#[test]
fn the_row_of_a_title_seen_elsewhere_is_created_never_that_of_a_silent_server() {
    let db = database();
    assert!(apply(&db, entry("vide", false, 0.0, None), NOW).is_empty());
    assert_eq!(local(&db, "vide"), None);

    assert_eq!(apply(&db, entry("vu", true, 0.0, Some(7_000.0)), NOW), ["vu"]);
    assert_eq!(local(&db, "vu"), Some((0, true, 7_000)));
    // Une lecture entamée ailleurs, datée : sa position est reprise.
    assert_eq!(
        apply(&db, entry("entame", false, 4_200.0, Some(8_000.0)), NOW),
        ["entame"]
    );
    assert_eq!(local(&db, "entame"), Some((4_200, false, 8_000)));
}

#[test]
fn an_undated_seen_is_kept_when_the_device_knows_nothing() {
    let db = database();
    assert_eq!(apply(&db, entry("item1", true, 0.0, None), NOW), ["item1"]);
    assert_eq!(local(&db, "item1"), Some((0, true, NOW)));

    // Une progression locale existe : sans date, rien ne dit qui est le plus récent.
    set_playback_state(&db, "u", "item2", 400, false, false, 1_000).expect("progression");
    assert!(apply(&db, entry("item2", true, 0.0, None), NOW).is_empty());
    assert_eq!(local(&db, "item2"), Some((400, false, 1_000)));
}

#[test]
fn an_unmark_from_the_web_is_followed_unless_a_report_is_pending() {
    let db = database();
    set_playback_state(&db, "u", "item1", 0, true, false, 1_000).expect("progression");
    let unmarked = entry("item1", false, 0.0, None);
    let pending = HashSet::from(["item1".to_owned()]);

    let held = apply_server_user_data(&db, "u", std::slice::from_ref(&unmarked), NOW, &pending).expect("rapprochement");
    assert!(held.is_empty());
    assert_eq!(local(&db, "item1").map(|state| state.1), Some(true));

    // Une position restante n'est pas un « dé-marquage » : rien ne bouge.
    assert!(apply(&db, entry("item1", false, 300.0, None), NOW).is_empty());

    assert_eq!(apply(&db, unmarked, NOW), ["item1"]);
    assert_eq!(local(&db, "item1"), Some((0, false, NOW)));
}

#[test]
fn switching_to_seen_arms_the_auto_deletion_and_the_reverse_lifts_it() {
    let db = database();
    let mut watched = spec();
    watched.auto_delete_after_watch = true;
    let file = claim(&db, &watched);
    set_auto_delete(&db, "u", file, true, 30, 1_000);
    let deadline = || -> Option<i64> {
        db.query_row(
            "SELECT delete_scheduled_at FROM claims WHERE file_id = ?",
            [file],
            |row| row.get(0),
        )
        .expect("lecture")
    };

    apply(&db, entry("item1", true, 0.0, Some(5_000.0)), NOW);
    // L'échéance part de MAINTENANT (en secondes), pas de la date du serveur.
    assert_eq!(deadline(), Some(NOW / 1_000 + 30 * 60));

    apply(&db, entry("item1", false, 0.0, None), NOW + 1);
    assert_eq!(deadline(), None);
    assert_eq!(local(&db, "item1").map(|state| state.1), Some(false));
}

#[test]
fn neither_another_account_nor_the_report_queue_is_touched() {
    let db = database();
    set_playback_state(&db, "autre", "item1", 50, false, false, 1_000).expect("progression");

    apply(&db, entry("item1", true, 0.0, Some(5_000.0)), NOW);

    let other: (i64, i64) = db
        .query_row(
            "SELECT position_ticks, played FROM playback_state WHERE jellyfin_user_id = 'autre'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("lecture");
    assert_eq!(other, (50, 0));
    assert_eq!(count_rows(&db, "report_queue"), 0);
    assert_eq!(count_rows(&db, "playback_state"), 2);
}

#[test]
fn the_desktop_command_applies_a_batch_and_spares_the_pending_titles() {
    let db = database();
    set_playback_state(&db, "u", "attend", 0, true, false, 1_000).expect("progression");
    set_playback_state(&db, "u", "libre", 0, true, false, 1_000).expect("progression");
    set_playback_state(&db, "u", "ancien", 10, false, false, 9_000).expect("progression");
    let entries = [
        entry("libre", false, 0.0, None),
        entry("attend", false, 0.0, None),
        entry("ancien", false, 99.0, Some(5_000.0)),
        entry("neuf", false, 1_500.0, Some(6_000.0)),
    ];

    let changed = reconcile_playback(&db, "u", &entries, &["attend".to_owned(), "inconnu".to_owned()], NOW)
        .expect("rapprochement");

    // Dans l'ordre des faits du serveur ; le titre dont un rapport attend n'a pas bougé.
    assert_eq!(changed, ["libre", "neuf"]);
    assert_eq!(local(&db, "attend"), Some((0, true, 1_000)));
    assert_eq!(local(&db, "libre"), Some((0, false, NOW)));
    assert_eq!(local(&db, "ancien"), Some((10, false, 9_000)));
    assert_eq!(local(&db, "neuf"), Some((1_500, false, 6_000)));
}

#[test]
fn a_number_out_of_the_integer_mould_never_lands_as_a_float_in_the_base() {
    // Hors d'atteinte (les ticks de Jellyfin sont des entiers) : tronqué, jamais un REAL.
    let db = database();
    assert_eq!(apply(&db, entry("item1", false, 900.5, Some(5_000.0)), NOW), ["item1"]);
    assert_eq!(local(&db, "item1"), Some((900, false, 5_000)));
    let kind: String = db
        .query_row("SELECT typeof(position_ticks) FROM playback_state", [], |row| {
            row.get(0)
        })
        .expect("lecture");
    assert_eq!(kind, "integer");
}

#[test]
fn only_the_complete_files_of_the_account_count() {
    let db = database();
    let first = claim(&db, &spec());
    set_status(&db, first, OfflineStatus::Complete, None, 1_000).expect("statut");
    let mut queued = spec();
    queued.identity.item_id = "item2".to_owned();
    queued.identity.media_source_id = "ms2".to_owned();
    queued.rel_path = "media/item2/o.mkv".to_owned();
    claim(&db, &queued);
    let mut theirs = spec();
    theirs.user_id = "autre".to_owned();
    theirs.identity.item_id = "item3".to_owned();
    theirs.identity.media_source_id = "ms3".to_owned();
    theirs.rel_path = "media/item3/o.mkv".to_owned();
    let third = claim(&db, &theirs);
    set_status(&db, third, OfflineStatus::Complete, None, 1_000).expect("statut");

    assert_eq!(complete_item_ids(&db, "u").expect("lecture"), ["item1"]);

    // Deux variantes complètes du même titre : une seule fois ; les titres dans l'ordre.
    let light = claim(&db, &light_spec());
    set_status(&db, light, OfflineStatus::Complete, None, 1_000).expect("statut");
    let mut earlier = spec();
    earlier.identity.item_id = "item0".to_owned();
    earlier.rel_path = "media/item0/o.mkv".to_owned();
    let zero = claim(&db, &earlier);
    set_status(&db, zero, OfflineStatus::Complete, None, 1_000).expect("statut");
    assert_eq!(complete_item_ids(&db, "u").expect("lecture"), ["item0", "item1"]);
    assert_eq!(complete_item_ids(&db, "autre").expect("lecture"), ["item3"]);
    assert!(complete_item_ids(&db, "personne").expect("lecture").is_empty());
}

#[test]
fn pruning_removes_old_synced_reports_and_unsynced_duplicates() {
    let db = database();
    set_playback_state(&db, "u", "item1", 10, false, true, 1_000).expect("progression");
    set_playback_state(&db, "u", "item1", 20, false, true, 2_000).expect("progression");
    set_playback_state(&db, "u", "item1", 30, false, true, 3_000).expect("progression");
    set_playback_state(&db, "u", "item2", 5, false, true, 4_000).expect("progression");
    set_playback_state(&db, "u", "item2", 6, false, true, 5_000).expect("progression");
    set_playback_state(&db, "autre", "item1", 1, false, true, 1_000).expect("progression");
    set_playback_state(&db, "autre", "item1", 2, false, true, 2_000).expect("progression");
    mark_item_synced(&db, "u", "item2", 999).expect("marquage");

    let removed = prune_report_queue(&db, "u", 4_500).expect("élagage");

    // item1 : deux doublons non synchronisés partent, le plus récent reste ;
    // item2 : le rapport synchronisé d'avant 4 500 part, l'autre reste.
    assert_eq!(removed, 3);
    let positions: Vec<i64> = pending_reports(&db, "u")
        .expect("lecture")
        .iter()
        .map(|report| report.position_ticks)
        .collect();
    assert_eq!(positions, [30]);
    // Les deux rapports de l'autre compte sont intacts.
    assert_eq!(count_rows(&db, "report_queue"), 2 + 2);
    // Plus rien à élaguer : zéro.
    assert_eq!(prune_report_queue(&db, "u", 4_500).ok(), Some(0));
}

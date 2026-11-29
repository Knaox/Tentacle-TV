//! La mise en file (`enqueue.test.ts`). Deux choses s'y jouent qu'on ne voit
//! qu'en cas de problème : le refus GLOBAL quand la place manque, et la
//! validation des identifiants, qui finissent dans un nom de fichier.

use rusqlite::Connection;

use super::kit::count_rows;
use crate::offline::engine::enqueue::{
    EnqueueError, EnqueueItem, OfflineEnqueueOutcome, enqueue_batch, media_rel_path, needed_bytes_for, validate_batch,
};
use crate::offline::engine::listing::{OfflineListEntry, list_for_user};
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::testing::database;

pub(super) const GIB: i64 = 1024 * 1024 * 1024;

pub(super) fn item() -> EnqueueItem {
    EnqueueItem {
        item_id: "item1".to_owned(),
        media_source_id: "ms1".to_owned(),
        variant: "original".to_owned(),
        preset: None,
        container_ext: "mkv".to_owned(),
        expected_size: Some(GIB),
        estimated_size: None,
        kind: "movie".to_owned(),
        series_id: None,
        season_id: None,
        library_id: None,
        runtime_ticks: None,
        title: Some("Un film".to_owned()),
        series_name: None,
        index_number: None,
        parent_index_number: None,
        auto_delete_after_watch: false,
        auto_delete_delay_minutes: 0,
        audio_stream_index: None,
        burn_subtitle_index: None,
        subtitles: None,
    }
}

pub(super) fn light(expected_size: Option<i64>, estimated_size: Option<i64>) -> EnqueueItem {
    EnqueueItem {
        variant: "light".to_owned(),
        preset: Some("p720".to_owned()),
        expected_size,
        estimated_size,
        ..item()
    }
}

fn titled(item_id: &str, expected_size: i64) -> EnqueueItem {
    EnqueueItem {
        item_id: item_id.to_owned(),
        expected_size: Some(expected_size),
        ..item()
    }
}

fn enqueue(db: &Connection, items: &[EnqueueItem], free: i64) -> Result<OfflineEnqueueOutcome, EnqueueError> {
    enqueue_batch(db, "u", items, free, 1_000, CAPACITY_MARGIN_BYTES)
}

pub(super) fn accepted(db: &Connection, items: &[EnqueueItem]) -> OfflineEnqueueOutcome {
    let outcome = enqueue(db, items, 100 * GIB).expect("le lot passe");
    assert!(outcome.accepted);
    outcome
}

pub(super) fn first(db: &Connection) -> OfflineListEntry {
    list_for_user(db, "u")
        .expect("la liste")
        .into_iter()
        .next()
        .expect("une entrée")
}

fn code(result: Result<OfflineEnqueueOutcome, EnqueueError>) -> &'static str {
    result.err().map_or("accepté", |error| error.code())
}

#[test]
fn an_empty_batch_is_refused() {
    assert_eq!(code(enqueue(&database(), &[], 100 * GIB)), "empty-batch");
}

#[test]
fn what_cannot_enter_a_file_name_is_refused() {
    let with = |change: fn(&mut EnqueueItem)| {
        let mut bad = item();
        change(&mut bad);
        bad
    };
    // Les valeurs qu'un client fautif enverrait.
    let bad = [
        with(|item| item.item_id = String::new()),
        with(|item| item.item_id = "../evil".to_owned()),
        with(|item| item.item_id = "a".repeat(65)),
        with(|item| item.media_source_id = "ms/1".to_owned()),
        with(|item| item.container_ext = String::new()),
        with(|item| item.container_ext = "MKV".to_owned()),
        with(|item| item.container_ext = "trop-long".to_owned()),
        with(|item| item.preset = Some("P720".to_owned())),
        with(|item| item.variant = "bogus".to_owned()),
        with(|item| item.kind = "serie".to_owned()),
    ];
    for bad in bad {
        let db = database();
        assert_eq!(
            code(enqueue(&db, std::slice::from_ref(&bad), 100 * GIB)),
            "invalid-item",
            "{bad:?}"
        );
        assert_eq!(count_rows(&db, "files") + count_rows(&db, "item_meta"), 0);
    }
    // Aux bornes : 64 caractères, tirets, majuscules ; une extension de 5.
    let edge = EnqueueItem {
        item_id: "A".repeat(64),
        media_source_id: "0-9-a-Z".to_owned(),
        container_ext: "m2ts5".to_owned(),
        ..item()
    };
    assert!(validate_batch(&[edge]).is_ok());
}

#[test]
fn an_invalid_batch_enqueues_nothing_not_even_part_of_it() {
    let db = database();
    let batch = [item(), titled("../evil", GIB)];
    assert_eq!(code(enqueue(&db, &batch, 100 * GIB)), "invalid-item");
    assert_eq!(count_rows(&db, "files"), 0);
}

#[test]
fn the_original_carries_its_container_the_light_its_preset() {
    assert_eq!(media_rel_path(&item()), "media/item1/original-ms1.mkv");
    let p1080 = EnqueueItem {
        preset: Some("p1080".to_owned()),
        ..light(None, None)
    };
    assert_eq!(media_rel_path(&p1080), "media/item1/light-ms1-p1080.mp4");
    // Palier absent : le défaut d'origine, pour rester compatible avec l'existant.
    let no_preset = EnqueueItem {
        preset: None,
        ..light(None, None)
    };
    assert_eq!(media_rel_path(&no_preset), "media/item1/light-ms1-p720.mp4");
}

#[test]
fn the_whole_batch_is_refused_when_room_is_missing() {
    let db = database();
    let season: Vec<EnqueueItem> = (1..=3).map(|n| titled(&format!("ep{n}"), 2 * GIB)).collect();
    // 6 Gio demandés + 2 de marge : 7 ne suffisent pas.
    let outcome = enqueue(&db, &season, 7 * GIB).expect("une réponse, pas un refus de forme");
    assert_eq!(
        outcome,
        OfflineEnqueueOutcome {
            accepted: false,
            needed_bytes: 6 * GIB,
            free_bytes: 7 * GIB,
            file_ids: Vec::new()
        }
    );
    assert_eq!(count_rows(&db, "files") + count_rows(&db, "item_meta"), 0);
}

#[test]
fn the_batch_is_accepted_when_the_margin_is_respected() {
    let db = database();
    let outcome = enqueue(&db, &[item()], 3 * GIB + 1).expect("le lot passe");
    assert!(outcome.accepted);
    assert_eq!(outcome.file_ids.len(), 1);
    // STRICTEMENT plus que le besoin et la marge : à l'octet près, c'est non.
    assert!(!enqueue(&database(), &[item()], 3 * GIB).expect("une réponse").accepted);
    assert_eq!(CAPACITY_MARGIN_BYTES, 2 * GIB);
    // Une marge moindre (un téléphone) laisse passer.
    let phone = enqueue_batch(&database(), "u", &[item()], 3 * GIB, 1_000, GIB).expect("le lot passe");
    assert!(phone.accepted);
}

#[test]
fn a_need_beyond_any_disk_is_refused_never_an_overflow() {
    let db = database();
    let huge = [titled("item1", i64::MAX - 10), titled("item2", i64::MAX - 10)];
    let outcome = enqueue(&db, &huge, i64::MAX).expect("une réponse");
    assert_eq!((outcome.accepted, outcome.needed_bytes), (false, i64::MAX));
    assert_eq!(count_rows(&db, "files"), 0);
}

#[test]
fn transfers_already_promised_enter_the_count() {
    let db = database();
    accepted(&db, &[titled("item1", 5 * GIB)]);
    // Le second lot doit compter le premier, encore en file.
    assert_eq!(needed_bytes_for(&db, &[titled("item2", 3 * GIB)]).ok(), Some(8 * GIB));
}

#[test]
fn a_file_already_there_does_not_count_twice_a_canceled_one_does() {
    let db = database();
    accepted(&db, &[item()]);
    db.execute("UPDATE files SET status = 'complete', bytes_done = 1073741824", [])
        .expect("le statut");
    // On va s'accrocher à l'existant, pas le reprendre.
    assert_eq!(needed_bytes_for(&db, &[item()]).ok(), Some(0));
    db.execute("UPDATE files SET status = 'canceled'", [])
        .expect("le statut");
    assert_eq!(needed_bytes_for(&db, &[item()]).ok(), Some(GIB));
}

#[test]
fn the_estimate_wins_over_the_announced_size() {
    let db = database();
    assert_eq!(needed_bytes_for(&db, &[light(None, Some(2 * GIB))]).ok(), Some(2 * GIB));
    assert_eq!(
        needed_bytes_for(&db, &[light(Some(GIB), Some(2 * GIB))]).ok(),
        Some(2 * GIB)
    );
    // Zéro n'est pas « absent » : une estimation nulle l'emporte encore.
    assert_eq!(needed_bytes_for(&db, &[light(Some(GIB), Some(0))]).ok(), Some(0));
    assert_eq!(needed_bytes_for(&db, &[light(None, None)]).ok(), Some(0));
}

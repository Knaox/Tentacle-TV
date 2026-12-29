//! Le lot : où il commence, ce qui reste, l'ordre où la file se lit.

use super::*;

fn copy(file_id: i64, status: &str, created_at: i64, bytes: (i64, Option<i64>)) -> KeptMusicTrack {
    KeptMusicTrack {
        file_id,
        track_key: format!("jf:{file_id}"),
        title: format!("t{file_id}"),
        status: status.to_owned(),
        bytes_done: bytes.0,
        expected_size: bytes.1,
        created_at,
        track_json: "{}".to_owned(),
        ..KeptMusicTrack::default()
    }
}

fn paused(mut copy: KeptMusicTrack) -> KeptMusicTrack {
    copy.paused_by_user = true;
    copy
}

fn preparing(mut copy: KeptMusicTrack) -> KeptMusicTrack {
    copy.preparing = Some(true);
    copy
}

#[test]
fn nothing_on_the_way_shows_nothing() {
    let tracks = [
        copy(1, "complete", 10, (9, Some(9))),
        copy(2, "canceled", 11, (0, Some(9))),
    ];
    assert_eq!(lot_of(&tracks), None);
}

#[test]
fn the_lot_starts_with_what_is_on_the_way_not_with_yesterday() {
    let today = 1 + LOT_GAP_MS * 3;
    let tracks = [
        copy(1, "complete", 1, (100, Some(100))),
        copy(2, "complete", 2, (100, Some(100))),
        copy(3, "complete", today, (100, Some(100))),
        copy(4, "complete", today + 1, (100, Some(100))),
        copy(5, "downloading", today + 2, (50, Some(100))),
        copy(6, "queued", today + 3, (0, Some(100))),
    ];
    let lot = lot_of(&tracks).expect("un lot");
    assert_eq!((lot.done, lot.total, lot.bytes_done), (2, 4, 250));
    assert_eq!(
        (lot.bytes_total, lot.fraction, lot.estimated),
        (Some(400.0), 0.625, false)
    );
}

#[test]
fn an_unknown_size_is_estimated_and_said() {
    let known = lot_of(&[
        copy(1, "complete", 10, (200, Some(200))),
        copy(2, "queued", 10, (0, None)),
    ])
    .map(|lot| (lot.bytes_total, lot.estimated));
    assert_eq!(known, Some((Some(400.0), true)));
    // Aucune taille : la barre suit les titres.
    let none = lot_of(&[copy(1, "queued", 10, (0, None)), copy(2, "queued", 10, (0, None))])
        .map(|lot| (lot.bytes_total, lot.fraction, lot.estimated));
    assert_eq!(none, Some((None, 0.0, false)));
}

#[test]
fn what_is_left_is_only_what_comes_by_itself() {
    let tracks = [
        copy(1, "downloading", 10, (400, Some(1_000))),
        copy(2, "queued", 10, (0, Some(1_000))),
        copy(3, "error", 10, (0, Some(1_000))),
        paused(copy(4, "paused", 10, (0, Some(1_000)))),
    ];
    assert_eq!(lot_of(&tracks).map(|lot| lot.remaining), Some(1_600.0));
}

#[test]
fn a_server_that_prepares_is_not_a_broken_connection() {
    let waiting = |id| preparing(copy(id, "paused", id, (0, None)));
    let done = copy(1, "complete", 1, (9, Some(9)));
    assert_eq!(
        lot_of(&[done.clone(), waiting(2), waiting(3)]).map(|lot| lot.server_pacing),
        Some(true)
    );
    let arriving = copy(4, "downloading", 4, (5, Some(9)));
    assert_eq!(
        lot_of(&[done, waiting(2), arriving]).map(|lot| lot.server_pacing),
        Some(false)
    );
}

#[test]
fn the_queue_reads_from_what_arrives_to_what_failed() {
    let tracks = [
        copy(1, "error", 10, (0, None)),
        paused(copy(2, "paused", 11, (0, None))),
        copy(3, "queued", 12, (0, None)),
        preparing(copy(4, "downloading", 13, (0, None))),
        copy(5, "downloading", 14, (1, None)),
    ];
    let order: Vec<i64> = lot_of(&tracks)
        .map(|lot| lot.queue.iter().map(|copy| copy.file_id).collect())
        .unwrap_or_default();
    assert_eq!(order, [5, 4, 3, 2, 1]);
}

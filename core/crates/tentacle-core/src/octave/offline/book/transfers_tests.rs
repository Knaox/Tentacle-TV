//! La file des transferts : le temps qui reste, le blocage.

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

#[test]
fn a_file_that_stops_moving_is_said_and_time_comes_from_what_the_whole_queue_receives() {
    let mut book = KeptBook {
        tracks: vec![
            copy(1, "downloading", 10, (0, Some(10_000_000))),
            copy(2, "queued", 10, (0, Some(10_000_000))),
        ],
        ..KeptBook::default()
    };
    book.pace.lang = "fr".to_owned();
    book.pace.running(&book.tracks.clone(), 0);
    for second in 1..=6_i64 {
        book.tracks[0].bytes_done = second * 1_000_000;
        book.pace.received(1_000_000, second as u64 * 1_000);
    }
    let now = view(&book, 6_000, 0);
    assert_eq!(now.left_text.as_deref(), Some("moins d'une minute"), "{now:?}");
    assert!(now.rate_text.is_some() && !now.stalled);
    let later = view(&book, 6_000 + STALL_MS, 0);
    assert!(later.stalled && later.left_text.is_none());
}

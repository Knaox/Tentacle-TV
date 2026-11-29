//! La file persistée des rapports, dite en mots. La preuve contre le
//! TypeScript (les scénarios des cas communs) est dans `outbox_replay_tests`.

use super::*;

const START: f64 = 1_000_000.0;

fn me() -> OutboxOwner {
    OutboxOwner {
        user_id: "u1".to_owned(),
        device_id: "tv1".to_owned(),
    }
}

fn state(item_id: &str, seconds: f64) -> TrackingPlaybackState {
    TrackingPlaybackState {
        item_id: item_id.to_owned(),
        media_source_id: Some(item_id.to_owned()),
        play_session_id: None,
        play_method: TrackingPlayMethod::DirectPlay,
        position_ticks: seconds * 10_000_000.0,
        is_paused: false,
        audio_stream_index: None,
        subtitle_stream_index: None,
        can_seek: None,
        volume_level: None,
        is_muted: None,
    }
}

#[test]
fn a_stop_is_kept_until_the_server_took_it_and_is_written_as_before() {
    let mut outbox = PlaybackOutbox::new();
    let mark = outbox.note_stop(state("a", 120.0), Some(&me()), START);
    assert_eq!(
        outbox.stored().as_deref(),
        Some(
            r#"{"a":{"state":{"itemId":"a","mediaSourceId":"a","playMethod":"DirectPlay","positionTicks":1200000000,"isPaused":false},"owner":{"userId":"u1","deviceId":"tv1"},"kind":"stop","recordedAt":1000000,"attempts":0}}"#
        )
    );
    assert!(outbox.settle("a", mark));
    assert_eq!(outbox.stored(), None);
}

#[test]
fn a_newer_entry_survives_the_confirmation_of_an_older_one() {
    let mut outbox = PlaybackOutbox::new();
    let first = outbox.note_stop(state("a", 120.0), Some(&me()), START);
    outbox.note_live(state("a", 10.0), Some(&me()), false, START + 5_000.0);
    assert!(!outbox.settle("a", first));
    let kind = outbox.entries().get("a").map(|entry| entry.kind);
    assert_eq!(kind, Some(OutboxKind::Live));
}

#[test]
fn the_live_position_is_noted_now_and_then_and_at_once_on_an_edge() {
    let mut outbox = PlaybackOutbox::new();
    let ticks = |outbox: &PlaybackOutbox| outbox.entries().get("a").map(|entry| entry.state.position_ticks);
    let soon = START + LIVE_NOTE_MS - 1.0;
    assert!(outbox.note_live(state("a", 10.0), Some(&me()), false, START));
    assert!(!outbox.note_live(state("a", 11.0), Some(&me()), false, soon));
    assert_eq!(ticks(&outbox), Some(100_000_000.0));
    assert!(outbox.note_live(state("a", 12.0), Some(&me()), true, soon));
    assert_eq!(ticks(&outbox), Some(120_000_000.0));
}

#[test]
fn without_a_session_nothing_is_noted_nor_flushed() {
    let mut outbox = PlaybackOutbox::new();
    assert!(!outbox.note_live(state("a", 10.0), None, false, START));
    assert_eq!(outbox.note_stop(state("a", 10.0), None, START), 0.0);
    assert_eq!(outbox.stored(), None);
    outbox.note_stop(state("a", 10.0), Some(&me()), START);
    // Même périmée, l'entrée attend la session : rien ne part ni ne se jette.
    let mut flush = OutboxFlush::start(&outbox, None);
    let step = flush.advance(&mut outbox, START + OUTBOX_MAX_AGE_MS + 1.0);
    let result = OutboxFlushResult::default();
    assert_eq!(step, OutboxFlushStep::Done { result });
    assert!(outbox.stored().is_some());
}

#[test]
fn a_flush_asks_then_sends_and_a_mute_server_keeps_everything() {
    let mut outbox = PlaybackOutbox::new();
    outbox.note_stop(state("a", 300.0), Some(&me()), START);
    outbox.note_stop(state("b", 30.0), Some(&me()), START);
    let ask = |item_id: &str| OutboxFlushStep::LastPlayedAt {
        item_id: item_id.to_owned(),
    };
    let mut flush = OutboxFlush::start(&outbox, Some(&me()));
    assert_eq!(flush.advance(&mut outbox, START), ask("a"));
    let send = flush.last_played(&mut outbox, OutboxLastPlayed::Never, START);
    assert!(matches!(send, OutboxFlushStep::SendStop { ref item_id, .. } if item_id == "a"));
    assert_eq!(flush.stop_sent(&mut outbox, true, START), ask("b"));
    let done = flush.last_played(&mut outbox, OutboxLastPlayed::Unreachable, START);
    let result = OutboxFlushResult {
        sent: 1.0,
        dropped: 0.0,
        kept: 1.0,
    };
    assert_eq!(done, OutboxFlushStep::Done { result });
    assert_eq!(outbox.entries().keys(), ["b"]);
}

#[test]
fn a_more_recent_playback_of_the_title_is_never_overwritten() {
    let mut outbox = PlaybackOutbox::new();
    outbox.note_stop(state("a", 300.0), Some(&me()), START);
    let mut flush = OutboxFlush::start(&outbox, Some(&me()));
    flush.advance(&mut outbox, START);
    let done = flush.last_played(&mut outbox, OutboxLastPlayed::At { at: START + 60_000.0 }, START);
    let result = OutboxFlushResult {
        sent: 0.0,
        dropped: 1.0,
        kept: 0.0,
    };
    assert_eq!(done, OutboxFlushStep::Done { result });
    assert_eq!(outbox.stored(), None);
}

#[test]
fn an_unreadable_storage_is_an_empty_outbox_and_a_malformed_entry_is_skipped() {
    let mut outbox = PlaybackOutbox::new();
    for raw in [
        None,
        Some(""),
        Some("{pas du json"),
        Some("null"),
        Some("42"),
        Some("[]"),
    ] {
        outbox.read(raw);
        assert!(outbox.entries().is_empty(), "{raw:?}");
    }
    outbox.note_stop(state("a", 1.0), Some(&me()), START);
    let stored = outbox.stored().unwrap();
    let with_garbage = stored.replacen('{', r#"{"x":{"kind":"stop"},"#, 1);
    outbox.read(Some(&with_garbage));
    assert_eq!(outbox.entries().keys(), ["a"]);
    assert_eq!(outbox.stored(), Some(stored));
}

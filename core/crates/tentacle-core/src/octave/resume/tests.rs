use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::octave::parity_kit::{canonical, expand_tracks, fnv1a, tracks_from};
use crate::octave::playability::PlayabilityBook;
use crate::octave::queue::{CreateQueueOptions, QueueRunner, enqueue, play_next};
use crate::octave::track::fixtures::library;
use crate::parity;

fn queue_of(count: usize, cursor: i64) -> QueueState {
    let mut run = QueueRunner::scripted(QueueUids::default(), PlayabilityBook::default(), vec![0.0]);
    let tracks: Vec<_> = (0..count).map(|i| library(&i.to_string())).collect();
    run.create(&tracks, cursor, &CreateQueueOptions::default())
}

#[test]
fn keeps_a_window_around_the_current_track() {
    let saved = save_playback(&queue_of(500, 300), true, 12_345.6, RESUME_MAX_TRACKS).unwrap();
    assert_eq!(saved.tracks.len(), 200);
    assert_eq!(saved.cursor, 20, "vingt titres déjà passés sont gardés");
    assert_eq!(saved.tracks[20].key(), "jf:300");
    assert_eq!(saved.position_ms, Some(12_346));
}

#[test]
fn an_unreadable_position_is_kept_as_null() {
    let saved = save_playback(&queue_of(3, 1), true, f64::NAN, RESUME_MAX_TRACKS).unwrap();
    assert_eq!(saved.position_ms, None);
    assert_eq!(serde_json::to_value(&saved).unwrap()["positionMs"], Value::Null);
    assert_eq!(
        save_playback(&queue_of(3, 1), true, -8.0, RESUME_MAX_TRACKS)
            .unwrap()
            .position_ms,
        Some(0)
    );
}

#[test]
fn a_saved_session_comes_back_with_fresh_entries() {
    let saved = save_playback(&queue_of(4, 2), true, 900.0, RESUME_MAX_TRACKS).unwrap();
    let mut uids = QueueUids::default();
    let revived = revive_playback(&serde_json::to_value(&saved).unwrap(), &mut uids).unwrap();
    assert_eq!(revived.queue.cursor, 2);
    assert_eq!(revived.queue.items[0].uid, "r1");
    assert_eq!(revived.position_ms, json!(900));
    assert_eq!(uids.revive, 4);
    assert!(revive_playback(&json!({ "v": 2 }), &mut uids).is_none());
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Recipe {
    uid_seq: u64,
    random: Vec<f64>,
    tracks: Vec<Value>,
    start_index: i64,
    options: CreateQueueOptions,
    play_next: Vec<Value>,
    enqueue: Vec<Value>,
    cursor: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveInput {
    recipe: Recipe,
    has_current: bool,
    position_ms: f64,
    max: Option<i64>,
}

fn cook(recipe: Recipe) -> QueueState {
    let uids = QueueUids {
        queue: recipe.uid_seq,
        revive: 0,
    };
    let mut run = QueueRunner::scripted(uids, PlayabilityBook::default(), recipe.random);
    let mut queue = run.create(
        &tracks_from(expand_tracks(&recipe.tracks)),
        recipe.start_index,
        &recipe.options,
    );
    if let Some(next) = play_next(&queue, &tracks_from(expand_tracks(&recipe.play_next)), &mut run.uids) {
        queue = next;
    }
    if let Some(next) = enqueue(&queue, &tracks_from(expand_tracks(&recipe.enqueue)), &mut run.uids) {
        queue = next;
    }
    if let Some(cursor) = recipe.cursor {
        queue.cursor = cursor;
    }
    queue
}

#[test]
fn saving_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<SaveInput, Option<Value>>("octave/resume-save.cases.json");
    assert!(cases.len() >= 25, "le jeu de cas communs est trop mince");
    for case in cases {
        let queue = cook(case.input.recipe);
        let saved = save_playback(
            &queue,
            case.input.has_current,
            case.input.position_ms,
            case.input.max.unwrap_or(RESUME_MAX_TRACKS),
        );
        let got = saved.map(|saved| {
            let lines: Vec<String> = saved.tracks.iter().map(|track| canonical(&track.0)).collect();
            let mut value = serde_json::to_value(&saved).unwrap();
            let fields = value.as_object_mut().unwrap();
            fields.insert("trackCount".to_owned(), json!(saved.tracks.len()));
            fields.insert("tracksDigest".to_owned(), json!(fnv1a(&lines.join("\n"))));
            if saved.tracks.len() > 6 {
                fields.insert("tracks".to_owned(), Value::Null);
            }
            value
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Revived {
    revive_seq: u64,
    revived: Option<Value>,
    restored_at: Option<Value>,
}

#[test]
fn reviving_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Value, Revived>("octave/resume-revive.cases.json");
    assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut uids = QueueUids {
            queue: 0,
            revive: case.expected.revive_seq,
        };
        let revived = revive_playback(&case.input, &mut uids);
        assert_eq!(
            revived.as_ref().map(restored_position),
            case.expected.restored_at,
            "position de reprise — {}",
            case.name
        );
        assert_eq!(
            revived.map(|r| serde_json::to_value(r).unwrap()),
            case.expected.revived,
            "{}",
            case.name
        );
    }
}

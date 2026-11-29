use serde::Deserialize;
use serde_json::Value;

use super::*;
use crate::octave::parity_kit::{as_map, expand_in, queue_digest, tracks_from};
use crate::octave::playability::{PlayabilityBook, PlayabilityPatch};
use crate::octave::track::fixtures::{external, library};
use crate::parity;

fn runner() -> QueueRunner {
    QueueRunner::scripted(QueueUids::default(), PlayabilityBook::default(), vec![0.0])
}

fn keys(items: &[QueueItem]) -> Vec<&str> {
    items.iter().map(|item| item.track.key()).collect()
}

#[test]
fn the_user_queue_always_plays_before_the_rest_of_the_context() {
    let mut run = runner();
    let q = run.create(
        &[library("a"), library("b"), library("c")],
        0,
        &CreateQueueOptions::default(),
    );
    let q = play_next(&q, &[library("x")], &mut run.uids).unwrap();
    let q = enqueue(&q, &[library("y")], &mut run.uids).unwrap();
    let q = play_next(&q, &[library("z")], &mut run.uids).unwrap();
    assert_eq!(keys(&q.items), ["jf:a", "jf:z", "jf:x", "jf:y", "jf:b", "jf:c"]);
    let sections = queue_sections(&q);
    assert_eq!(keys(&sections.user_queue), ["jf:z", "jf:x", "jf:y"]);
    assert_eq!(keys(&sections.context_queue), ["jf:b", "jf:c"]);
}

#[test]
fn an_unavailable_track_stays_in_the_queue_and_is_never_played() {
    let mut run = runner();
    let grey =
        crate::octave::track::fixtures::from(serde_json::json!({ "key": "ext:demo:g", "unavailable": "notPublic" }));
    let q = run.create(&[grey, external("b"), library("c")], 0, &CreateQueueOptions::default());
    assert_eq!(q.cursor, 1, "le départ saute le titre grisé");
    assert_eq!(q.items.len(), 3);
    assert_eq!(previous(&q, 0.0, &run.book), PreviousOutcome::Restart);
}

#[test]
fn jumping_to_the_current_entry_gives_a_new_queue() {
    let mut run = runner();
    let q = run.create(&[library("a"), library("b")], 0, &CreateQueueOptions::default());
    let uid = q.items[0].uid.clone();
    assert_eq!(jump_to(&q, &uid), Some(q.clone()));
    assert_eq!(jump_to(&q, "absent"), None);
}

#[test]
fn the_host_draws_shuffle_without_losing_a_track() {
    let host = crate::host::testing::TestHost::new();
    let mut run = QueueRunner::with_random(QueueUids::default(), PlayabilityBook::default(), host.context().random);
    let tracks: Vec<_> = (0..200).map(|i| library(&i.to_string())).collect();
    let options = CreateQueueOptions {
        shuffle: Some(true),
        ..CreateQueueOptions::default()
    };
    let q = run.create(&tracks, 7, &options);
    assert_eq!(q.items[0].track.key(), "jf:7");
    let mut seen: Vec<&str> = keys(&q.items);
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 200, "un battage ne perd ni ne double un titre");
    assert_ne!(keys(&q.items), tracks.iter().map(|t| t.key()).collect::<Vec<_>>());
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Start {
    tracks: Vec<Value>,
    start_index: i64,
    options: CreateQueueOptions,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    uid_seq: u64,
    random: Vec<f64>,
    learned: Vec<(String, PlayabilityPatch)>,
    kept: Vec<String>,
    start: Value,
    gestures: Vec<Value>,
}

#[derive(Deserialize)]
struct Expected {
    created: String,
    steps: Vec<String>,
    r#final: Option<Value>,
}

fn outcome_word(outcome: QueueOutcome) -> String {
    serde_json::to_value(outcome)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[test]
fn matches_the_typescript_queue_on_the_shared_cases() {
    let cases = parity::load::<Scenario, Expected>("octave/queue.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    let mut steps_checked = 0;
    for case in cases {
        let name = &case.name;
        let mut book = PlayabilityBook::default();
        book.announce(as_map(case.input.learned));
        book.set_kept(case.input.kept);
        let uids = QueueUids {
            queue: case.input.uid_seq,
            revive: 0,
        };
        let mut run = QueueRunner::scripted(uids, book, case.input.random);
        let mut start_value = case.input.start;
        expand_in(&mut start_value);
        let start: Start =
            serde_json::from_value(start_value).unwrap_or_else(|e| panic!("départ illisible — {name} : {e}"));
        let mut queue = run.create(&tracks_from(start.tracks), start.start_index, &start.options);
        assert_eq!(
            queue_digest(&queue, &run.book),
            case.expected.created,
            "naissance — {name}"
        );
        for (index, (mut raw, expected)) in case.input.gestures.into_iter().zip(&case.expected.steps).enumerate() {
            expand_in(&mut raw);
            let gesture: QueueGesture = serde_json::from_value(raw.clone())
                .unwrap_or_else(|e| panic!("geste illisible — {name} : {e} — {raw}"));
            let step = run.apply(&queue, &gesture);
            if let Some(next) = step.queue {
                queue = next;
            }
            let got = format!("{} {}", outcome_word(step.outcome), queue_digest(&queue, &run.book));
            assert_eq!(&got, expected, "geste n° {index} ({raw}) — {name}");
            steps_checked += 1;
        }
        if let Some(expected) = case.expected.r#final {
            assert_eq!(serde_json::to_value(&queue).unwrap(), expected, "file finale — {name}");
        }
    }
    assert!(steps_checked >= 2_000, "trop peu de gestes comparés : {steps_checked}");
}

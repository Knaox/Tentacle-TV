use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::octave::parity_kit::as_map;
use crate::octave::track::fixtures;
use crate::parity;

fn patch(playable: &str, reason: Option<&str>) -> PlayabilityPatch {
    PlayabilityPatch {
        playable: playable.to_owned(),
        reason: reason.map(str::to_owned),
    }
}

#[test]
fn a_library_track_always_plays() {
    let track =
        fixtures::from(json!({ "key": "jf:1", "jellyfinId": "1", "playable": "no", "unavailable": "notPublic" }));
    assert_eq!(track_playability(&track), PLAYABLE);
}

#[test]
fn unknown_is_never_greyed() {
    let track = fixtures::from(json!({ "key": "ext:demo:1", "playable": "unknown", "unavailable": "notPublic" }));
    assert_eq!(track_playability(&track), UNKNOWN);
}

#[test]
fn an_unknown_reason_reads_as_other() {
    let track = fixtures::from(json!({ "key": "ext:demo:1", "playable": "no", "playableReason": "futureWord" }));
    assert_eq!(track_playability(&track).reason, Some("other"));
}

#[test]
fn the_book_forgets_the_oldest_beyond_its_bound() {
    let mut book = PlayabilityBook::default();
    book.announce((0..LEARNED_MAX + 5).map(|i| (format!("ext:demo:{i}"), patch("no", None))));
    assert!(book.learned("ext:demo:4").is_none());
    assert!(book.learned("ext:demo:5").is_some());
    // Redit à l'identique : rien ne change, rien n'est dit.
    assert!(book.announce([("ext:demo:9".to_owned(), patch("no", None))]).is_empty());
    // « unknown » n'apprend rien.
    assert!(
        book.announce([("ext:demo:9".to_owned(), patch("unknown", None))])
            .is_empty()
    );
    assert_eq!(book.learned("ext:demo:9"), Some(&patch("no", None)));
}

#[test]
fn a_kept_track_is_never_unavailable() {
    let track = fixtures::from(json!({ "key": "ext:demo:1", "unavailable": "notStreamable" }));
    let mut book = PlayabilityBook::default();
    assert!(is_track_unavailable(&track, &book));
    book.set_kept(["ext:demo:1".to_owned()]);
    assert!(!is_track_unavailable(&track, &book));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    track: Value,
    #[serde(default)]
    learned: Vec<(String, PlayabilityPatch)>,
    #[serde(default)]
    kept: Vec<String>,
    #[serde(default)]
    patch: Option<PlayabilityPatch>,
    actions: UnplayableActionsInput,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expected {
    playability: Value,
    unavailable: bool,
    notice: Value,
    /// Le titre après `withPlayability(patch)` ; `null` : le même objet.
    patched: Option<Value>,
    learned: Option<Value>,
}

#[test]
fn matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Input, Expected>("octave/playability.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let track = fixtures::from(case.input.track);
        let mut book = PlayabilityBook::default();
        book.announce(as_map(case.input.learned));
        book.set_kept(case.input.kept);
        let name = &case.name;
        assert_eq!(
            serde_json::to_value(track_playability(&track)).unwrap(),
            case.expected.playability,
            "playability — {name}"
        );
        assert_eq!(
            is_track_unavailable(&track, &book),
            case.expected.unavailable,
            "unavailable — {name}"
        );
        assert_eq!(
            serde_json::to_value(unplayable_notice(&track, case.input.actions)).unwrap(),
            case.expected.notice,
            "notice — {name}"
        );
        let patched = case
            .input
            .patch
            .and_then(|p| with_playability(&track, &p.playable, p.reason.as_deref()));
        assert_eq!(
            patched.map(|t| serde_json::to_value(t).unwrap()),
            case.expected.patched,
            "patched — {name}"
        );
        let learned = with_learned_playability(&track, &book);
        assert_eq!(
            learned.map(|t| serde_json::to_value(t).unwrap()),
            case.expected.learned,
            "learned — {name}"
        );
    }
}

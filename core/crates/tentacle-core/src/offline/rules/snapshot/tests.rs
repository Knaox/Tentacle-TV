//! Le snapshot, éprouvé seul puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::offline::rules::js_json::js_json_parse;
use crate::parity;

#[test]
fn a_contract_taken_during_an_analysis_is_to_be_asked_again() {
    let pending = r#"{"version":1,"itemId":"x","segments":[],"analysisPending":true}"#;
    assert!(segments_need_refresh(Some(pending)));
    assert!(!segments_need_refresh(Some(
        r#"{"version":1,"itemId":"x","segments":[]}"#
    )));
    // Pas le contrat (une page d'erreur, l'ancien format) : rien à rafraîchir ici.
    assert!(!segments_need_refresh(Some(r#"{"analysisPending":true}"#)));
    assert!(!segments_need_refresh(Some("{oops")) && !segments_need_refresh(None));
    assert_eq!(segments_rel_path("abc"), "meta/abc/segments.json");
    assert_eq!(segments_url("http://s", "abc"), "http://s/api/playback/segments/abc");
}

#[test]
fn a_dto_gives_its_numbers_truncated_and_a_film_gives_none() {
    let episode = episode_numbers_of(br#"{"IndexNumber":3.7,"ParentIndexNumber":1}"#);
    assert_eq!((episode.index, episode.parent), (Some(3.0), Some(1.0)));
    assert!(episode_numbers_of(br#"{"Name":"Film"}"#).is_empty());
    assert!(episode_numbers_of(b"{oops").is_empty());
    assert_eq!(item_json_rel_path("abc"), "meta/abc/item.json");
}

#[derive(Deserialize)]
struct SegmentsInput {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SegmentsExpected {
    readable: bool,
    pending: bool,
    needs_refresh: bool,
}

#[test]
fn the_segments_guard_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<SegmentsInput, SegmentsExpected>("offline/snapshot.segments.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let (expected, name) = (&case.expected, &case.name);
        let raw = js_json_parse(&case.input.text);
        assert_eq!(raw.is_some(), expected.readable, "lisible — {name}");
        let pending = raw.as_ref().is_some_and(analysis_pending);
        assert_eq!(pending, expected.pending, "analyse — {name}");
        let refresh = segments_need_refresh(Some(&case.input.text));
        assert_eq!(refresh, expected.needs_refresh, "à rafraîchir — {name}");
    }
}

#[derive(Deserialize)]
struct NumbersInput {
    bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct NumbersExpected {
    applied: bool,
    index: Option<f64>,
    parent: Option<f64>,
}

#[test]
fn the_episode_numbers_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<NumbersInput, NumbersExpected>("offline/snapshot.episodeNumbers.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let numbers = episode_numbers_of(&case.input.bytes);
        assert_eq!(!numbers.is_empty(), case.expected.applied, "écrit — {}", case.name);
        assert_eq!(numbers.index, case.expected.index, "épisode — {}", case.name);
        assert_eq!(numbers.parent, case.expected.parent, "saison — {}", case.name);
    }
}

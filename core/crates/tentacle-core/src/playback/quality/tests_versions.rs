//! Les versions d'un titre et leur ordre, éprouvés seuls puis contre le TypeScript.

use std::cmp::Ordering;

use serde::Deserialize;

use super::js_collate::js_locale_compare_numeric;
use super::*;
use crate::parity;

fn source(id: &str, name: Option<&str>, height: Option<f64>) -> MediaVersionSource {
    MediaVersionSource {
        id: id.to_owned(),
        name: name.map(str::to_owned),
        media_streams: height.map(|height| {
            vec![QualityMediaStream {
                kind: Some("Video".to_owned()),
                height: Some(height),
                ..QualityMediaStream::default()
            }]
        }),
    }
}

fn labels(versions: &[MediaVersion]) -> Vec<&str> {
    versions.iter().map(|version| version.label.as_str()).collect()
}

fn ids(versions: &[MediaVersion]) -> Vec<&str> {
    versions.iter().map(|version| version.id.as_str()).collect()
}

#[test]
fn nothing_to_choose_with_one_source_or_none() {
    assert_eq!(media_versions(None), []);
    assert_eq!(media_versions(Some(&[source("a", Some("1080p"), None)])), []);
}

#[test]
fn the_order_is_stable_whatever_jellyfin_puts_first() {
    // Jellyfin met en tête la dernière version lue : l'ordre affiché ne bouge pas.
    let one = [source("a", Some("1080p"), None), source("b", Some("720p"), None)];
    let other = [source("b", Some("720p"), None), source("a", Some("1080p"), None)];
    assert_eq!(ids(&media_versions(Some(&one))), ["a", "b"]);
    assert_eq!(ids(&media_versions(Some(&other))), ["a", "b"]);
}

#[test]
fn the_same_definition_sorts_by_name_and_a_nameless_source_says_its_definition() {
    let cuts = [
        source("t", Some("Théâtrale"), Some(1080.0)),
        source("d", Some("Director's Cut"), Some(1080.0)),
    ];
    assert_eq!(labels(&media_versions(Some(&cuts))), ["Director's Cut", "Théâtrale"]);
    let nameless = [source("a", Some(""), Some(2160.0)), source("b", None, None)];
    assert_eq!(labels(&media_versions(Some(&nameless))), ["2160p", "Version 2"]);
}

fn id_of(source: &MediaVersionSource) -> &str {
    &source.id
}

#[test]
fn the_requested_version_is_read_if_the_title_has_it_else_the_first() {
    let sources = [source("a", None, None), source("b", None, None)];
    let picked = |version: Option<&str>| pick_media_source(Some(&sources), version, id_of).map(id_of);
    assert_eq!(picked(Some("b")), Some("b"));
    assert_eq!(picked(Some("inconnue")), Some("a"));
    assert_eq!(picked(Some("")), Some("a"));
    assert_eq!(picked(None), Some("a"));
    assert!(pick_media_source(Some(&[]), Some("b"), id_of).is_none());
    assert!(pick_media_source(None, Some("b"), id_of).is_none());
}

#[test]
fn the_natural_order_matches_javascript_on_the_shared_cases() {
    let cases = parity::load::<(String, String), i8>("playback/quality.jsLocaleCompare.cases.json");
    assert!(cases.len() >= 700, "le jeu de cas communs est trop mince");
    let mut decided = [0_usize; 3];
    for case in cases {
        let (a, b) = &case.input;
        let order = js_locale_compare_numeric(a, b);
        let sign = match order {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
        assert_eq!(sign, case.expected, "{}", case.name);
        // L'ordre est antisymétrique : (b, a) dit l'inverse.
        assert_eq!(
            js_locale_compare_numeric(b, a),
            order.reverse(),
            "inverse — {}",
            case.name
        );
        decided[usize::try_from(sign + 1).unwrap()] += 1;
    }
    assert!(
        decided.iter().all(|count| *count >= 30),
        "les trois issues doivent être éprouvées : {decided:?}"
    );
}

#[test]
fn the_versions_match_the_typescript_rule_on_the_shared_cases() {
    let cases =
        parity::load::<Option<Vec<MediaVersionSource>>, Vec<MediaVersion>>("playback/quality.mediaVersions.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(media_versions(case.input.as_deref()), case.expected, "{}", case.name);
    }
}

fn indexed_id(source: &(usize, String)) -> &str {
    &source.1
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PickInput {
    ids: Option<Vec<String>>,
    version_id: Option<String>,
}

#[test]
fn the_picked_source_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PickInput, Option<usize>>("playback/quality.pickMediaSource.cases.json");
    assert!(cases.len() >= 35, "le jeu de cas communs est trop mince");
    for case in cases {
        let sources: Option<Vec<(usize, String)>> = case.input.ids.map(|ids| ids.into_iter().enumerate().collect());
        let picked = pick_media_source(sources.as_deref(), case.input.version_id.as_deref(), indexed_id);
        assert_eq!(picked.map(|source| source.0), case.expected, "{}", case.name);
    }
}

//! Le choix de pistes mémorisé, et ce que dit le titre d'une piste.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::*;

fn stream(kind: &str, index: f64, language: &str) -> TrackMediaStream {
    TrackMediaStream {
        kind: Some(kind.to_owned()),
        index: Some(index),
        language: Some(language.to_owned()),
        ..TrackMediaStream::default()
    }
}

fn streams() -> Vec<TrackMediaStream> {
    vec![
        stream("Audio", 1.0, "jpn"),
        stream("Audio", 2.0, "fre"),
        TrackMediaStream {
            is_forced: Some(true),
            display_title: Some("Français - Forced".to_owned()),
            ..stream("Subtitle", 3.0, "fre")
        },
        TrackMediaStream {
            title: Some("Signs & Songs".to_owned()),
            ..stream("Subtitle", 4.0, "fre")
        },
        stream("Subtitle", 5.0, "eng"),
    ]
}

fn choice(
    audio_lang: Option<&str>,
    subtitle_lang: Option<&str>,
    subtitle_mode: ItemTrackChoiceMode,
) -> ItemTrackChoice {
    ItemTrackChoice {
        audio_lang: audio_lang.map(str::to_owned),
        subtitle_lang: subtitle_lang.map(str::to_owned),
        subtitle_mode,
    }
}

#[test]
fn it_keeps_languages_never_indexes_and_the_mode_of_the_track() {
    let streams = streams();
    assert_eq!(
        item_track_choice_from_streams(&streams, 2.0, None),
        choice(Some("fre"), None, ItemTrackChoiceMode::None)
    );
    assert_eq!(
        item_track_choice_from_streams(&streams, 1.0, Some(3.0)),
        choice(Some("jpn"), Some("fre"), ItemTrackChoiceMode::Forced)
    );
    assert_eq!(
        item_track_choice_from_streams(&streams, 1.0, Some(4.0)),
        choice(Some("jpn"), Some("fre"), ItemTrackChoiceMode::Signs)
    );
    assert_eq!(
        item_track_choice_from_streams(&streams, 1.0, Some(5.0)),
        choice(Some("jpn"), Some("eng"), ItemTrackChoiceMode::Always)
    );
}

#[test]
fn an_unknown_index_breaks_nothing() {
    assert_eq!(
        item_track_choice_from_streams(&streams(), 99.0, Some(-1.0)),
        choice(None, None, ItemTrackChoiceMode::None)
    );
    // Un index de sous-titre que rien ne porte : pas de langue, des sous-titres complets.
    assert_eq!(
        item_track_choice_from_streams(&streams(), 1.0, Some(99.0)),
        choice(Some("jpn"), None, ItemTrackChoiceMode::Always)
    );
}

#[test]
fn the_composed_label_says_forced_in_french_too() {
    // Jellyfin 12 nomme les pistes dans la langue de la requête.
    let titled = |display_title: &str| TrackMediaStream {
        display_title: Some(display_title.to_owned()),
        ..stream("Subtitle", 6.0, "eng")
    };
    let mode =
        |display_title: &str| item_track_choice_from_streams(&[titled(display_title)], 1.0, Some(6.0)).subtitle_mode;
    assert_eq!(mode("English - Forcé - SUBRIP"), ItemTrackChoiceMode::Forced);
    assert_eq!(mode("Pas forcément utile"), ItemTrackChoiceMode::Always);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChoiceInput {
    streams: Vec<TrackMediaStream>,
    audio_index: f64,
    subtitle_index: Option<f64>,
}

#[test]
fn the_choice_is_that_of_the_typescript() {
    let cases = parity::load::<ChoiceInput, ItemTrackChoice>("playback/tracks.trackChoice.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        assert_eq!(
            item_track_choice_from_streams(&input.streams, input.audio_index, input.subtitle_index),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct TitleInput {
    title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TitleExpected {
    forced_by_preferences: bool,
    by_title: ItemTrackChoiceMode,
    by_display_title: ItemTrackChoiceMode,
}

#[test]
fn the_title_marks_are_those_of_both_typescript_patterns() {
    let cases = parity::load::<TitleInput, TitleExpected>("playback/tracks.titleMarks.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let title = case.input.title.as_str();
        assert_eq!(
            title_says_forced(title),
            case.expected.forced_by_preferences,
            "forcée — {name}"
        );
        let mode = if title_says_signs(title) {
            ItemTrackChoiceMode::Signs
        } else if title_says_forced(title) {
            ItemTrackChoiceMode::Forced
        } else {
            ItemTrackChoiceMode::Always
        };
        assert_eq!(mode, case.expected.by_title, "titre — {name}");
        assert_eq!(mode, case.expected.by_display_title, "libellé — {name}");
        // Et par la règle entière : la piste que seul son titre décrit.
        let subtitle = TrackMediaStream {
            kind: Some("Subtitle".to_owned()),
            index: Some(2.0),
            title: Some(title.to_owned()),
            ..TrackMediaStream::default()
        };
        assert_eq!(
            item_track_choice_from_streams(&[subtitle], 1.0, Some(2.0)).subtitle_mode,
            case.expected.by_title,
            "règle — {name}"
        );
    }
}

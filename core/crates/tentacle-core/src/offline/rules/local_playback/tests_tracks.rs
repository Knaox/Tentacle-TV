//! Langues et pistes d'un fichier local, éprouvées seules puis contre le
//! TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

fn track(lang: Option<&str>, title: Option<&str>, codec: Option<&str>) -> OfflineLocalTrackInput {
    OfflineLocalTrackInput {
        lang: lang.map(str::to_owned),
        title: title.map(str::to_owned),
        codec: codec.map(str::to_owned),
        ..OfflineLocalTrackInput::default()
    }
}

#[test]
fn three_letter_codes_come_down_to_their_primary_subtag_and_their_name() {
    assert_eq!(primary_lang_subtag(Some("fre")).as_deref(), Some("fr"));
    assert_eq!(primary_lang_subtag(Some("xx")).as_deref(), Some("xx"));
    assert_eq!(primary_lang_subtag(Some("xyz")), None);
    assert_eq!(language_display_name(Some("fre"), "fr"), Some("Français"));
    assert_eq!(language_display_name(Some("fr-BE"), "en"), Some("French (Belgium)"));
    assert_eq!(
        language_display_name(Some("zh_hant"), "fr"),
        Some("Chinois (traditionnel)")
    );
    // Une région inconnue retombe sur la langue seule.
    assert_eq!(language_display_name(Some("fr-XX"), "fr"), Some("Français"));
    assert_eq!(language_display_name(Some("zzz"), "fr"), None);
}

#[test]
fn a_label_names_the_language_keeps_the_flags_apart_and_ends_with_the_codec() {
    let label = |track: &OfflineLocalTrackInput| format_local_track_label(track, "fr", "Piste 3");
    assert_eq!(label(&track(Some("fre"), None, None)), "Français");
    assert_eq!(label(&track(Some("ger"), None, Some("aac"))), "Allemand - AAC");
    // Un titre qui ne fait que répéter un drapeau n'apporte rien.
    assert_eq!(label(&track(Some("fr"), Some("Forced"), None)), "Français — Forced");
    assert_eq!(
        label(&track(Some("en"), Some("English (SDH)"), None)),
        "Anglais — English — SDH"
    );
    let commentary = track(Some("fr"), Some("Commentaire du réalisateur"), None);
    assert_eq!(label(&commentary), "Français — Commentaire du réalisateur");
    assert_eq!(label(&track(Some("zzz"), None, None)), "ZZZ");
    assert_eq!(label(&track(None, None, None)), "Piste 3");
}

#[test]
fn signs_and_songs_are_whole_words() {
    assert_eq!(subtitle_mode_of(true, Some("Signs"), None), OfflineSubtitleMode::Forced);
    assert_eq!(
        subtitle_mode_of(false, None, Some("Signs & Songs")),
        OfflineSubtitleMode::Signs
    );
    assert_eq!(
        subtitle_mode_of(false, Some("Designs"), None),
        OfflineSubtitleMode::Always
    );
}

#[derive(Deserialize)]
struct CodeInput {
    code: Option<String>,
}

#[derive(Deserialize)]
struct NameInput {
    tag: Option<String>,
    locale: String,
}

#[derive(Deserialize)]
struct Tables {
    groups: Vec<Vec<String>>,
    names: Vec<(String, String, String)>,
}

#[test]
fn the_languages_match_the_typescript_rules_on_the_shared_cases() {
    let codes = parity::load::<CodeInput, Option<String>>("offline/localPlayback.langSubtags.cases.json");
    assert!(codes.len() >= 150, "le jeu de cas communs est trop mince");
    for case in codes {
        assert_eq!(
            primary_lang_subtag(case.input.code.as_deref()),
            case.expected,
            "{}",
            case.name
        );
    }
    let names = parity::load::<NameInput, Option<String>>("offline/localPlayback.langNames.cases.json");
    assert!(names.len() >= 250, "le jeu de cas communs est trop mince");
    for case in names {
        let name = language_display_name(case.input.tag.as_deref(), &case.input.locale);
        assert_eq!(name, case.expected.as_deref(), "{}", case.name);
    }
    let tables = parity::load::<serde_json::Value, Tables>("offline/localPlayback.langTables.cases.json");
    for case in tables {
        let groups: Vec<Vec<&str>> = case
            .expected
            .groups
            .iter()
            .map(|group| group.iter().map(String::as_str).collect())
            .collect();
        assert_eq!(groups, LANGUAGE_CODE_GROUPS.map(<[&str]>::to_vec), "groupes");
        let names: Vec<(&str, &str, &str)> = case
            .expected
            .names
            .iter()
            .map(|(key, fr, en)| (key.as_str(), fr.as_str(), en.as_str()))
            .collect();
        assert_eq!(names, LANGUAGE_NAMES, "noms");
    }
}

#[derive(Deserialize)]
struct MatchInput {
    native: Vec<OfflineNativeAudioTrack>,
    streams: Vec<OfflineSnapshotStream>,
    file: OfflineFileAudioHint,
}

#[derive(Deserialize)]
struct MatchExpected {
    audio: Vec<OfflineSnapshotStream>,
    matched: Vec<Option<OfflineSnapshotStream>>,
    labels: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModeInput {
    forced: bool,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    display_title: Option<String>,
}

#[test]
fn the_track_matching_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MatchInput, MatchExpected>("offline/localPlayback.trackNames.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        assert_eq!(audio_streams_of(&input.streams), expected.audio, "flux — {name}");
        let matched = match_audio_streams(&input.native, &input.streams, &input.file);
        assert_eq!(matched, expected.matched, "appariement — {name}");
        let labels: Vec<String> = matched
            .iter()
            .enumerate()
            .map(|(index, stream)| snapshot_track_label(stream.as_ref(), || format!("Piste {}", index + 1)))
            .collect();
        assert_eq!(labels, expected.labels, "libellés — {name}");
    }
    let modes = parity::load::<ModeInput, OfflineSubtitleMode>("offline/localPlayback.subtitleMode.cases.json");
    assert_eq!(modes.len(), 32);
    for case in modes {
        let input = &case.input;
        let mode = subtitle_mode_of(input.forced, input.title.as_deref(), input.display_title.as_deref());
        assert_eq!(mode, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct LabelInput {
    track: OfflineLocalTrackInput,
    locale: String,
    fallback: String,
}

#[test]
fn the_track_labels_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LabelInput, String>("offline/localPlayback.trackLabels.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let label = format_local_track_label(&case.input.track, &case.input.locale, &case.input.fallback);
        assert_eq!(label, case.expected, "{}", case.name);
    }
}

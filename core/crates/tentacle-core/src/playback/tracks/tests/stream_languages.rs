//! Les langues d'un média : le code à deux lettres, les codes d'un genre de piste.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::*;

fn stream(kind: &str, language: Option<&str>) -> TrackMediaStream {
    TrackMediaStream {
        kind: Some(kind.to_owned()),
        index: Some(0.0),
        language: language.map(str::to_owned),
        ..TrackMediaStream::default()
    }
}

#[test]
fn bibliographic_codes_become_two_letters_and_und_says_nothing() {
    let code = |code: &str| normalize_language_code(Some(code));
    assert_eq!(code("fre").as_deref(), Some("fr"));
    assert_eq!(code("GER").as_deref(), Some("de"));
    assert_eq!(code("und"), None);
    assert_eq!(code("pt-br").as_deref(), Some("pt-br"));
    assert_eq!(code("xx1"), None);
    assert_eq!(normalize_language_code(None), None);
}

#[test]
fn a_code_named_like_an_object_property_says_nothing() {
    // ÉCART assumé, le seul de ce fichier : la table d'origine est un objet de
    // JavaScript, où « constructor » et « __proto__ » trouvent une propriété
    // héritée — `normalizeLanguageCode` y rend une FONCTION ou un objet, et
    // `streamLanguages` lève une erreur (vérifié). Aucun code de langue de
    // Jellyfin n'y arrive ; ici, ces codes ne disent rien.
    assert_eq!(normalize_language_code(Some("constructor")), None);
    assert_eq!(normalize_language_code(Some("__proto__")), None);
    let stream = TrackMediaStream {
        kind: Some("Audio".to_owned()),
        language: Some("constructor".to_owned()),
        ..TrackMediaStream::default()
    };
    assert!(stream_language_codes(&[stream], TrackStreamKind::Audio).is_empty());
}

#[test]
fn the_codes_of_a_kind_are_distinct_and_in_file_order() {
    let streams = [
        stream("Video", None),
        stream("Audio", Some("fre")),
        stream("Audio", Some("eng")),
        stream("Audio", Some("fra")),
        stream("Subtitle", Some("eng")),
    ];
    assert_eq!(stream_language_codes(&streams, TrackStreamKind::Audio), ["fr", "en"]);
    assert_eq!(stream_language_codes(&streams, TrackStreamKind::Subtitle), ["en"]);
    assert!(stream_language_codes(&[], TrackStreamKind::Audio).is_empty());
    // Sans `Intl.DisplayNames`, le code reste affiché en capitales.
    assert_eq!(
        stream_languages_without_intl(&streams, TrackStreamKind::Audio),
        ["FR", "EN"]
    );
    assert_eq!(language_name_without_intl("fre"), "FR");
    assert_eq!(language_name_without_intl(" und "), " UND ");
}

#[derive(Deserialize)]
struct CodeInput {
    code: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodeExpected {
    code: Option<String>,
    fallback_name: Option<String>,
}

#[test]
fn the_language_code_is_that_of_the_typescript() {
    let cases = parity::load::<CodeInput, CodeExpected>("playback/tracks.languageCode.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let code = case.input.code.as_deref();
        assert_eq!(normalize_language_code(code), case.expected.code, "code — {name}");
        assert_eq!(
            code.map(language_name_without_intl),
            case.expected.fallback_name,
            "repli — {name}"
        );
    }
}

#[derive(Deserialize)]
struct StreamsInput {
    #[serde(default)]
    streams: Option<Vec<TrackMediaStream>>,
    #[serde(rename = "type")]
    kind: TrackStreamKind,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StreamsExpected {
    without_intl: Vec<String>,
    codes: Vec<String>,
}

#[test]
fn the_languages_of_the_streams_are_those_of_the_typescript() {
    let cases = parity::load::<StreamsInput, StreamsExpected>("playback/tracks.streamLanguages.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let streams = case.input.streams.as_deref().unwrap_or_default();
        assert_eq!(
            stream_language_codes(streams, case.input.kind),
            case.expected.codes,
            "codes — {name}"
        );
        assert_eq!(
            stream_languages_without_intl(streams, case.input.kind),
            case.expected.without_intl,
            "repli — {name}"
        );
    }
}

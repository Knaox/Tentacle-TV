//! Les listes proposées, la langue d'une piste, les variantes.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::*;

#[test]
fn a_track_language_answers_its_aliases_whatever_the_case() {
    assert!(lang_matches(Some("fra"), "fre"));
    assert!(lang_matches(Some("FRANÇAIS"), "fr"));
    assert!(lang_matches(Some("ja"), "jpn"));
    assert!(lang_matches(Some("xx"), "XX"));
    assert!(!lang_matches(Some("eng"), "fre"));
    // Une piste sans langue ne répond à aucune préférence.
    assert!(!lang_matches(None, "fre"));
    assert!(!lang_matches(Some(""), ""));
}

#[test]
fn a_variant_code_is_a_language_then_a_tag() {
    assert_eq!(parse_variant("fre-vff"), ("fre", Some("vff")));
    assert_eq!(parse_variant("jpn"), ("jpn", None));
    assert_eq!(parse_variant("fre-"), ("fre", Some("")));
    assert_eq!(parse_variant("fre-vff-2"), ("fre", Some("vff-2")));
}

#[test]
fn a_title_says_its_variant_by_tag_or_by_name() {
    assert!(variant_matches_title(Some("Français (France)"), "vff"));
    assert!(variant_matches_title(Some("QUÉBEC 5.1"), "VFQ"));
    // « vf  » finit par un blanc : « VF 5.1 » est une VFF, « VF » seul non.
    assert!(variant_matches_title(Some("VF 5.1"), "vff"));
    assert!(!variant_matches_title(Some("VF"), "vff"));
    // Une variante inconnue se cherche telle quelle.
    assert!(variant_matches_title(Some("TrueFrench"), "truefrench"));
    assert!(!variant_matches_title(None, "vff"));
}

#[test]
fn a_variant_named_like_an_object_property_is_an_unknown_variant() {
    // ÉCART assumé, le seul de ce fichier : la table d'origine est un objet de
    // JavaScript, où « constructor » et « __proto__ » trouvent une propriété
    // héritée — la règle y LÈVE une erreur (`aliases.some is not a function`,
    // vérifié). Aucune préférence proposée ne porte ces variantes ; ici, elles
    // se cherchent telles quelles dans le titre, comme toute variante inconnue.
    assert!(variant_matches_title(Some("un titre constructor"), "constructor"));
    assert!(!variant_matches_title(Some("un titre"), "__proto__"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListsExpected {
    original_audio_lang: String,
    languages: Vec<LanguageRow>,
    subtitle_modes: Vec<ModeRow>,
}

#[derive(Deserialize)]
struct LanguageRow {
    code: String,
    label: String,
}

#[derive(Deserialize)]
struct ModeRow {
    value: SubtitleMode,
    label: String,
}

#[test]
fn the_offered_lists_are_those_of_the_typescript() {
    let cases = parity::load::<(), ListsExpected>("playback/tracks.languageLists.cases.json");
    assert_eq!(cases.len(), 1);
    for case in cases {
        assert_eq!(ORIGINAL_AUDIO_LANG, case.expected.original_audio_lang);
        let languages: Vec<(&str, &str)> = case
            .expected
            .languages
            .iter()
            .map(|row| (row.code.as_str(), row.label.as_str()))
            .collect();
        assert_eq!(
            LANGUAGES.map(|language| (language.code, language.label)).to_vec(),
            languages
        );
        let modes: Vec<(SubtitleMode, &str)> = case
            .expected
            .subtitle_modes
            .iter()
            .map(|row| (row.value, row.label.as_str()))
            .collect();
        assert_eq!(SUBTITLE_MODES.map(|mode| (mode.value, mode.label)).to_vec(), modes);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LangInput {
    track_lang: Option<String>,
    pref_lang: String,
}

#[test]
fn the_language_match_is_that_of_the_typescript() {
    let cases = parity::load::<LangInput, bool>("playback/tracks.langMatches.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            lang_matches(case.input.track_lang.as_deref(), &case.input.pref_lang),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct VariantInput {
    code: String,
    title: Option<String>,
    variant: String,
}

#[derive(Deserialize)]
struct VariantExpected {
    parsed: (String, Option<String>),
    matches: bool,
}

#[test]
fn the_variants_are_those_of_the_typescript() {
    let cases = parity::load::<VariantInput, VariantExpected>("playback/tracks.variant.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let (base, variant) = parse_variant(&case.input.code);
        assert_eq!(
            (base.to_owned(), variant.map(str::to_owned)),
            case.expected.parsed,
            "code — {name}"
        );
        assert_eq!(
            variant_matches_title(case.input.title.as_deref(), &case.input.variant),
            case.expected.matches,
            "titre — {name}"
        );
    }
}

//! Le libellé d'une piste en deux lignes.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::*;

fn words() -> TrackWords {
    TrackWords {
        default: "Par défaut".to_owned(),
        forced: "Forcé".to_owned(),
        external: "Externe".to_owned(),
    }
}

fn described(label: &str) -> (String, Option<String>) {
    let description = describe_track(label, &words());
    (description.title, description.detail)
}

fn expected(title: &str, detail: Option<&str>) -> (String, Option<String>) {
    (title.to_owned(), detail.map(str::to_owned))
}

#[test]
fn the_language_is_the_title_the_format_and_the_flags_are_said_in_words() {
    assert_eq!(
        described("English - SUBRIP - External"),
        expected("English", Some("SRT · Externe"))
    );
    assert_eq!(
        described("Français - EAC3 - 5.1 - Default"),
        expected("Français", Some("Dolby Digital+ · 5.1 · Par défaut"))
    );
}

#[test]
fn the_codec_added_between_parentheses_is_not_said_twice() {
    assert_eq!(
        described("Français - Dolby Digital - Default (AC3)"),
        expected("Français", Some("Dolby Digital · Par défaut"))
    );
    assert_eq!(
        trailing_codec("Français - Default (AC3)"),
        Some(("Français - Default", "AC3"))
    );
    // Pas de codec : une parenthèse qui n'en est pas une, une fin de ligne dans le libellé.
    assert_eq!(trailing_codec("Français (Canada"), None);
    assert_eq!(trailing_codec("Français (AC-3)"), None);
    assert_eq!(trailing_codec("Fran\nçais (AC3)"), None);
}

#[test]
fn a_label_without_detail_stays_as_it_is() {
    assert_eq!(described("Commentaires"), expected("Commentaires", None));
    // Rien à dire : le libellé d'origine, tel quel.
    assert_eq!(described(" - "), expected(" - ", None));
    assert_eq!(described("(AC3)"), expected("(AC3)", None));
}

#[derive(Deserialize)]
struct DescriptionInput {
    label: String,
    words: TrackWords,
}

#[derive(Deserialize)]
struct DescriptionExpected {
    description: TrackDescription,
    trailing: Option<(String, String)>,
}

#[test]
fn the_description_is_that_of_the_typescript() {
    let cases = parity::load::<DescriptionInput, DescriptionExpected>("playback/tracks.trackDescription.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let input = &case.input;
        assert_eq!(
            describe_track(&input.label, &input.words),
            case.expected.description,
            "libellé — {name}"
        );
        let trailing = trailing_codec(&input.label).map(|(head, codec)| (head.to_owned(), codec.to_owned()));
        assert_eq!(trailing, case.expected.trailing, "codec — {name}");
    }
}

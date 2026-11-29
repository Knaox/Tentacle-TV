//! La lecture d'un WebVTT, et la réplique de l'instant.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::subtitles::*;

/// Un WebVTT d'une réplique, et cette réplique lue.
fn first_cue(body: &str, settings: &str) -> SubtitleCue {
    let vtt = format!("WEBVTT\n\n00:00:01.000 --> 00:00:04.000 {settings}\n{body}\n");
    parse_vtt_cues(&vtt).remove(0)
}

fn first_text(cue: &SubtitleCue) -> &str {
    &cue.lines[0][0].text
}

#[test]
fn the_line_setting_anchors_the_cue_and_an_ass_anchor_wins() {
    assert_eq!(first_cue("Haut", "line:10%").anchor, SubtitleAnchor::Top);
    assert_eq!(
        first_cue("Milieu", "align:middle line:50%").anchor,
        SubtitleAnchor::Middle
    );
    assert_eq!(first_cue("Bas", "line:90%").anchor, SubtitleAnchor::Bottom);
    assert_eq!(first_cue("Bas", "").anchor, SubtitleAnchor::Bottom);
    assert_eq!(first_cue("{\\an2}Bas", "line:10%").anchor, SubtitleAnchor::Bottom);
}

#[test]
fn a_whole_crlf_file_is_read_header_note_identifiers_commas_and_order() {
    let vtt = [
        "WEBVTT",
        "",
        "NOTE ceci --> n'est pas une cue",
        "",
        "2",
        "00:00:05.000 --> 00:00:06.000",
        "Deuxième",
        "",
        "1",
        "00:00:01,000 --> 00:00:02,000",
        "Première",
        "",
    ]
    .join("\r\n");
    let cues = parse_vtt_cues(&vtt);
    let texts: Vec<&str> = cues.iter().map(first_text).collect();
    assert_eq!(texts, ["Première", "Deuxième"]);
    assert_eq!((cues[0].start, cues[1].end), (1.0, 6.0));
}

#[test]
fn a_lone_carriage_return_is_removed_never_turned_into_a_line_end() {
    // Le fichier n'est plus qu'une ligne, l'horodatage collé à l'en-tête : illisible.
    assert!(parse_vtt_cues("WEBVTT\r\r00:00:01.000 --> 00:00:02.000\rA\r").is_empty());
}

#[test]
fn timestamps_without_hours_are_read_and_an_empty_cue_is_dropped() {
    let cues = parse_vtt_cues("WEBVTT\n\n01:05.500 --> 01:07.000\nCourt\n");
    assert_eq!((cues[0].start, cues[0].end), (65.5, 67.0));
    assert!(parse_vtt_cues("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\n{\\fad(200,200)}   \n").is_empty());
    assert!(parse_vtt_cues("").is_empty());
    assert!(parse_vtt_cues("<html>404</html>").is_empty());
}

#[test]
fn the_cue_of_the_instant_bounds_included() {
    let cues = parse_vtt_cues("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nA\n\n00:00:05.000 --> 00:00:06.000\nB\n");
    assert_eq!(cue_index_at(&cues, 1.0), Some(0));
    assert_eq!(cue_index_at(&cues, 2.0), Some(0));
    assert_eq!(cue_at(&cues, 5.5), Some(&cues[1]));
    // Rien entre deux répliques, avant, après, ni sans répliques.
    for nothing in [3.0, 0.0, 9.0] {
        assert_eq!(cue_at(&cues, nothing), None);
    }
    assert_eq!(cue_at(&[], 1.0), None);
}

#[derive(Deserialize)]
struct VttInput {
    vtt: String,
}

#[test]
fn the_parser_is_that_of_the_typescript() {
    let cases = parity::load::<VttInput, Vec<SubtitleCue>>("playback/tracks.vtt.cases.json");
    assert!(cases.len() >= 120, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(parse_vtt_cues(&case.input.vtt), case.expected, "{}", case.name);
    }
}

/// Un instant : un nombre, ou le nom de ce qui ne tient pas en JSON.
#[derive(Deserialize)]
#[serde(untagged)]
enum Instant {
    Number(f64),
    Named(String),
}

impl Instant {
    fn seconds(&self) -> f64 {
        match self {
            Self::Number(seconds) => *seconds,
            Self::Named(name) => match name.as_str() {
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                _ => f64::NAN,
            },
        }
    }
}

#[derive(Deserialize)]
struct AtInput {
    cues: Vec<SubtitleCue>,
    t: Instant,
}

#[derive(Deserialize)]
struct AtExpected {
    index: Option<usize>,
    cue: Option<SubtitleCue>,
}

#[test]
fn the_cue_of_the_instant_is_that_of_the_typescript() {
    let cases = parity::load::<AtInput, AtExpected>("playback/tracks.cueAt.cases.json");
    assert!(cases.len() >= 130, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let t = case.input.t.seconds();
        assert_eq!(
            cue_index_at(&case.input.cues, t),
            case.expected.index,
            "indice — {name}"
        );
        assert_eq!(
            cue_at(&case.input.cues, t),
            case.expected.cue.as_ref(),
            "réplique — {name}"
        );
    }
}

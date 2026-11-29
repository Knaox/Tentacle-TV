//! SRT → WebVTT : l'en-tête, la virgule des millisecondes, le texte tel quel.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::subtitles::*;

#[test]
fn timestamps_are_converted_and_the_header_is_set_without_touching_the_text() {
    let srt = "\u{FEFF}1\r\n00:00:01,500 --> 00:00:03,250\r\nBonjour, <i>le monde</i>\r\n\r\n2\r\n00:01:02,000 --> 00:01:04,000\r\nDeuxième réplique\r\n";
    assert_eq!(
        srt_to_vtt(srt),
        "WEBVTT\n\n1\n00:00:01.500 --> 00:00:03.250\nBonjour, <i>le monde</i>\n\n2\n00:01:02.000 --> 00:01:04.000\nDeuxième réplique\n"
    );
}

#[test]
fn the_result_is_read_by_the_vtt_parser_of_the_overlay() {
    let vtt = srt_to_vtt("1\n00:00:01,000 --> 00:00:02,000\nUn\n\n2\n00:00:03,000 --> 00:00:04,500\nDeux\n");
    let cues = parse_vtt_cues(&vtt);
    assert_eq!(cues.len(), 2);
    assert_eq!((cues[1].start, cues[1].end), (3.0, 4.5));
}

#[test]
fn an_already_formed_vtt_is_not_damaged() {
    let vtt = srt_to_vtt("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nOk\n");
    assert_eq!(vtt, "WEBVTT\n\nWEBVTT\n\n00:00:01.000 --> 00:00:02.000\nOk\n");
}

#[test]
fn only_a_timing_line_is_rewritten() {
    // Une virgule du dialogue, un horodatage cité dans le texte : intacts.
    let vtt = srt_to_vtt("1\n00:00:01,000 --> 00:00:02,000\nÀ 00:00:09,999, il part\n");
    assert!(vtt.ends_with("\nÀ 00:00:09,999, il part\n"));
    // Trois chiffres d'heures : la ligne n'est pas une ligne de temps.
    assert_eq!(
        srt_to_vtt("100:00:01,500 --> 100:00:03,250"),
        "WEBVTT\n\n100:00:01,500 --> 100:00:03,250\n"
    );
    // Dans une ligne de temps, un horodatage à trois chiffres d'heures se lit par sa queue.
    assert_eq!(
        srt_to_vtt("00:00:01,500 --> 100:00:03,2504"),
        "WEBVTT\n\n00:00:01.500 --> 100:00:03.2504\n"
    );
    assert_eq!(srt_to_vtt(""), "WEBVTT\n\n\n");
}

#[derive(Deserialize)]
struct SrtInput {
    srt: String,
}

#[derive(Deserialize)]
struct SrtExpected {
    vtt: String,
    cues: Vec<SubtitleCue>,
}

#[test]
fn the_conversion_is_that_of_the_typescript() {
    let cases = parity::load::<SrtInput, SrtExpected>("playback/tracks.srt.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let vtt = srt_to_vtt(&case.input.srt);
        assert_eq!(vtt, case.expected.vtt, "conversion — {name}");
        assert_eq!(parse_vtt_cues(&vtt), case.expected.cues, "lecture — {name}");
    }
}

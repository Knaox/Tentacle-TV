//! Le nettoyage d'un WebVTT pour le lecteur web.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::subtitles::*;

const HEADER: &str = "WEBVTT\n\n";

fn clean(body: &str) -> String {
    sanitize_vtt(&format!("{HEADER}{body}")).unwrap_or_default()
}

#[test]
fn the_ass_anchor_becomes_a_cue_setting() {
    // Le défaut rapporté : « {\an8}BEEETAILLERE » affiché tel quel.
    assert_eq!(
        clean("00:00:05.000 --> 00:00:07.000\n{\\an8}BEEETAILLERE"),
        "WEBVTT\n\n00:00:05.000 --> 00:00:07.000 line:10%\nBEEETAILLERE\n"
    );
    assert!(clean("00:00:01.000 --> 00:00:02.000\n{\\an5}Au milieu").contains(" line:50%\n"));
    // Le bas de l'écran reste au navigateur.
    assert!(!clean("00:00:01.000 --> 00:00:02.000\nEn bas").contains("line:"));
}

#[test]
fn italic_and_bold_are_kept_decoration_is_stripped() {
    let kept = clean("00:00:01.000 --> 00:00:02.000\n{\\i1}penche{\\i0} et <b>gras</b>");
    assert!(kept.contains("<i>penche</i> et <b>gras</b>"));
    let stripped = clean("00:00:01.000 --> 00:00:02.000\n{\\pos(960,80)}{\\c&HFFFFFF&}{\\fad(200,200)}Bonjour");
    assert!(stripped.ends_with("\nBonjour\n"));
    // Un segment à plusieurs styles : souligné dedans, gras dehors.
    assert!(clean("00:00:01.000 --> 00:00:02.000\n{\\b1\\i1\\u1}x").ends_with("\n<b><i><u>x</u></i></b>\n"));
}

#[test]
fn the_dialogue_stays_text() {
    // Le « < » décodé par le découpage repart échappé, jamais nu.
    assert!(clean("00:00:01.000 --> 00:00:02.000\n5 &lt; 7 &amp; 3").ends_with("\n5 &lt; 7 &amp; 3\n"));
    // `\N` : une vraie ligne.
    assert!(clean("00:00:01.000 --> 00:00:02.000\nPremiere\\NSeconde").ends_with("\nPremiere\nSeconde\n"));
}

#[test]
fn timestamps_are_rewritten_without_drifting() {
    assert!(clean("01:02:03.456 --> 01:02:05.999\nTexte").contains("01:02:03.456 --> 01:02:05.999"));
    // 2,9996 s arrondit à 3 000 ms : jamais « 02.1000 ».
    assert!(clean("00:00:02.9996 --> 00:00:04.000\nTexte").contains("00:00:03.000 --> 00:00:04.000"));
    assert!(clean("00:59:59.9999 --> 01:00:01.000\nTexte").contains("01:00:00.000 --> "));
}

#[test]
fn nothing_readable_is_none_and_the_cues_keep_their_order() {
    assert_eq!(sanitize_vtt(""), None);
    assert_eq!(sanitize_vtt("<html>404</html>"), None);
    assert_eq!(sanitize_vtt(HEADER), None);
    assert_eq!(
        clean("00:00:03.000 --> 00:00:04.000\nDeux\n\n00:00:01.000 --> 00:00:02.000\nUn"),
        "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nUn\n\n00:00:03.000 --> 00:00:04.000\nDeux\n"
    );
}

#[derive(Deserialize)]
struct SanitizeInput {
    vtt: String,
}

#[test]
fn the_cleaning_is_that_of_the_typescript() {
    let cases = parity::load::<SanitizeInput, Option<String>>("playback/tracks.sanitize.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(sanitize_vtt(&case.input.vtt), case.expected, "{}", case.name);
    }
}

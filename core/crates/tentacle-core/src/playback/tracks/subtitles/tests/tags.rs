//! Le découpage d'une réplique : balises SRT, tags ASS, entités, ancrage.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::subtitles::*;

fn plain(text: &str) -> SubtitleSegment {
    SubtitleSegment {
        text: text.to_owned(),
        ..SubtitleSegment::default()
    }
}

fn bold(text: &str) -> SubtitleSegment {
    SubtitleSegment {
        bold: Some(true),
        ..plain(text)
    }
}

fn italic(text: &str) -> SubtitleSegment {
    SubtitleSegment {
        italic: Some(true),
        ..plain(text)
    }
}

fn underline(text: &str) -> SubtitleSegment {
    SubtitleSegment {
        underline: Some(true),
        ..plain(text)
    }
}

#[test]
fn srt_tags_are_read_and_entities_decoded() {
    let text = tokenize_cue_text("<i>Italique</i> &amp; <b>gras</b> <u>sous</u>");
    assert_eq!(
        text.lines,
        [[
            italic("Italique"),
            plain(" & "),
            bold("gras"),
            plain(" "),
            underline("sous")
        ]]
    );
    assert_eq!(text.anchor, None);
    // Une entité décodée reste du texte : pas d'italique.
    assert_eq!(tokenize_cue_text("&lt;i&gt; affiché").lines, [[plain("<i> affiché")]]);
}

#[test]
fn ass_overrides_anchor_and_style_without_leaking() {
    let text = tokenize_cue_text("{\\an8}{\\i1}Signe{\\i0} normal");
    assert_eq!(text.anchor, Some(SubtitleAnchor::Top));
    assert_eq!(text.lines, [[italic("Signe"), plain(" normal")]]);
    // Plusieurs tags dans un même bloc.
    let text = tokenize_cue_text("{\\an8\\b1}Multi-tags");
    assert_eq!(text.anchor, Some(SubtitleAnchor::Top));
    assert_eq!(text.lines, [[bold("Multi-tags")]]);
    // `\a` de l'ancien SSA, `\r`, et une graisse explicite.
    let text = tokenize_cue_text("{\\a6}{\\b1}Gras{\\r} normal {\\b700}épais");
    assert_eq!(text.anchor, Some(SubtitleAnchor::Top));
    assert_eq!(text.lines, [[bold("Gras"), plain(" normal "), bold("épais")]]);
}

#[test]
fn the_first_anchor_wins() {
    assert_eq!(
        tokenize_cue_text("{\\an2}x{\\an8}").anchor,
        Some(SubtitleAnchor::Bottom)
    );
    assert_eq!(tokenize_cue_text("{\\an5}x").anchor, Some(SubtitleAnchor::Middle));
    assert_eq!(tokenize_cue_text("{\\AN8}x").anchor, None);
}

#[test]
fn lines_break_on_ass_newlines_br_and_real_newlines() {
    assert_eq!(
        tokenize_cue_text("Ligne 1\\NLigne 2 {\\pos(960,80)}suite").lines,
        [[plain("Ligne 1")], [plain("Ligne 2 suite")]]
    );
    assert_eq!(
        tokenize_cue_text("Ligne A<br>Ligne B\nLigne C").lines,
        [[plain("Ligne A")], [plain("Ligne B")], [plain("Ligne C")]]
    );
}

#[test]
fn decoration_is_stripped_and_an_empty_cue_has_no_line() {
    assert_eq!(
        tokenize_cue_text("<v Bob><c.yellow>Coul</c> <00:00:02.500>karaoké").lines,
        [[plain("Coul karaoké")]]
    );
    assert!(tokenize_cue_text("{\\fad(200,200)}   ").lines.is_empty());
    // Un ouvrant sans fermant n'est pas une balise : il reste du texte.
    assert_eq!(tokenize_cue_text("a < b").lines, [[plain("a < b")]]);
}

#[test]
fn a_segment_serializes_only_its_active_flags() {
    let json = serde_json::to_string(&tokenize_cue_text("{\\an8}<b>a</b>b")).unwrap_or_default();
    assert_eq!(
        json,
        r#"{"lines":[[{"text":"a","bold":true},{"text":"b"}]],"anchor":"top"}"#
    );
    let json = serde_json::to_string(&tokenize_cue_text("a")).unwrap_or_default();
    assert_eq!(json, r#"{"lines":[[{"text":"a"}]]}"#);
}

#[derive(Deserialize)]
struct TagsInput {
    raw: String,
}

#[test]
fn the_tokenizer_is_that_of_the_typescript() {
    let cases = parity::load::<TagsInput, TokenizedCueText>("playback/tracks.subtitleTags.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(tokenize_cue_text(&case.input.raw), case.expected, "{}", case.name);
    }
}

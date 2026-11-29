//! Les pistes et les sous-titres, éprouvés PAR LA PORTE : les cas communs avec
//! le TypeScript y passent en JSON, comme un client les enverrait.

use serde_json::{Value, json};

use super::door_testing::{ask, replay, with_type};

#[test]
fn the_default_audio_track_is_the_one_typescript_picks() {
    replay(
        "playback/tracks.resolveAudio.cases.json",
        6,
        |input| with_type("resolveMediaTracks", input),
        Value::clone,
    );
}

#[test]
fn the_default_subtitles_follow_the_library_mode() {
    replay(
        "playback/tracks.resolveSubtitles.cases.json",
        6,
        |input| with_type("resolveMediaTracks", input),
        Value::clone,
    );
}

#[test]
fn an_explicit_track_change_remembers_two_languages_and_a_mode() {
    replay(
        "playback/tracks.trackChoice.cases.json",
        3,
        |input| with_type("trackChoiceFromStreams", input),
        Value::clone,
    );
}

#[test]
fn a_track_label_comes_back_in_two_lines() {
    replay(
        "playback/tracks.trackDescription.cases.json",
        5,
        |input| with_type("describeTrack", input),
        |expected| expected["description"].clone(),
    );
}

#[test]
fn a_cue_text_is_cut_into_styled_segments() {
    replay(
        "playback/tracks.subtitleTags.cases.json",
        5,
        |input| with_type("tokenizeCueText", input),
        Value::clone,
    );
}

#[test]
fn a_webvtt_file_gives_its_sorted_cues() {
    replay(
        "playback/tracks.vtt.cases.json",
        4,
        |input| with_type("parseVttCues", input),
        Value::clone,
    );
}

#[test]
fn an_srt_file_becomes_a_webvtt() {
    replay(
        "playback/tracks.srt.cases.json",
        3,
        |input| with_type("srtToVtt", input),
        |expected| expected["vtt"].clone(),
    );
}

#[test]
fn a_webvtt_is_cleaned_for_the_web_player_or_left_alone() {
    replay(
        "playback/tracks.sanitize.cases.json",
        4,
        |input| with_type("sanitizeVtt", input),
        Value::clone,
    );
}

#[test]
fn the_settings_get_their_languages_and_modes() {
    let reply = ask(json!({ "domain": "playback", "type": "trackLanguages" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["originalAudioLang"], "original");
    assert_eq!(reply["data"]["languages"].as_array().map(Vec::len), Some(39));
    let modes: Vec<&str> = reply["data"]["subtitleModes"]
        .as_array()
        .expect("les modes")
        .iter()
        .filter_map(|mode| mode["value"].as_str())
        .collect();
    assert_eq!(modes, ["none", "always", "forced", "signs"]);
}

#[test]
fn the_languages_of_a_kind_of_track_come_in_file_order() {
    let reply = ask(json!({
        "domain": "playback", "type": "streamLanguageCodes", "kind": "Audio",
        "streams": [
            { "Type": "Audio", "Language": "jpn" },
            { "Type": "Subtitle", "Language": "eng" },
            { "Type": "Audio", "Language": "fre" },
            { "Type": "Audio", "Language": "ja" },
        ],
    }));
    assert_eq!(reply["data"], json!(["ja", "fr"]));
}

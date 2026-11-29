//! Les pistes choisies par défaut : la préférence « VO », les variantes, les modes de sous-titres.

use serde::Deserialize;

use crate::parity;
use crate::playback::tracks::*;

fn audio(index: f64, language: &str) -> AudioTrackInfo {
    AudioTrackInfo {
        index,
        language: Some(language.to_owned()),
        is_default: None,
        title: None,
        is_original: None,
    }
}

fn subtitle(index: f64, language: &str, title: Option<&str>, is_forced: bool) -> SubtitleTrackInfo {
    SubtitleTrackInfo {
        index,
        language: Some(language.to_owned()),
        is_forced: is_forced.then_some(true),
        title: title.map(str::to_owned),
    }
}

fn pref(audio_lang: Option<&str>, subtitle_lang: Option<&str>, mode: &str) -> TrackLibraryPreference {
    TrackLibraryPreference {
        id: None,
        jellyfin_user_id: "u".to_owned(),
        library_id: "l".to_owned(),
        audio_lang: audio_lang.map(str::to_owned),
        subtitle_lang: subtitle_lang.map(str::to_owned),
        subtitle_mode: Some(mode.to_owned()),
    }
}

/// Doublage en première piste (par défaut), VO ensuite — l'épisode de Cowboy Bebop du banc.
fn bebop() -> Vec<AudioTrackInfo> {
    let dub = AudioTrackInfo {
        is_default: Some(true),
        ..audio(1.0, "fra")
    };
    vec![dub, audio(2.0, "jpn")]
}

fn marked(track: AudioTrackInfo) -> AudioTrackInfo {
    AudioTrackInfo {
        is_original: Some(true),
        ..track
    }
}

#[test]
fn the_original_language_of_the_title_wins_over_the_flag_of_another_track() {
    let tracks = vec![bebop().remove(0), marked(audio(2.0, "jpn"))];
    // Sans langue originale connue, la piste que le fichier marque.
    assert_eq!(original_audio_index(&tracks, None), Some(2.0));
    // La règle de Jellyfin 12 : la langue du titre d'abord.
    assert_eq!(original_audio_index(&tracks, Some("fr")), Some(1.0));
    // Faute de piste dans la langue originale, la piste marquée.
    assert_eq!(original_audio_index(&tracks, Some("ko")), Some(2.0));
    assert_eq!(original_audio_index(&bebop(), Some("ko")), None);
}

#[test]
fn among_the_tracks_of_the_original_language_the_marked_one() {
    let commentary = AudioTrackInfo {
        title: Some("Commentaire".to_owned()),
        ..audio(3.0, "jpn")
    };
    let tracks = vec![bebop().remove(0), commentary, marked(audio(2.0, "jpn"))];
    assert_eq!(original_audio_index(&tracks, Some("ja")), Some(2.0));
}

#[test]
fn the_vo_preference_falls_back_to_the_default_track_of_the_file() {
    let vo = pref(Some(ORIGINAL_AUDIO_LANG), None, "none");
    assert_eq!(
        resolve_media_tracks(Some(&vo), &bebop(), &[], Some("ja")).audio_index,
        Some(2.0)
    );
    // Jellyfin d'avant 12 : pas de langue originale connue.
    assert_eq!(
        resolve_media_tracks(Some(&vo), &bebop(), &[], None).audio_index,
        Some(1.0)
    );
    assert_eq!(
        resolve_media_tracks(Some(&vo), &bebop(), &[], Some("ko")).audio_index,
        Some(1.0)
    );
    // Une préférence de langue précise n'en est pas altérée.
    let japanese = pref(Some("jpn"), None, "none");
    assert_eq!(
        resolve_media_tracks(Some(&japanese), &bebop(), &[], Some("fr")).audio_index,
        Some(2.0)
    );
}

#[test]
fn without_a_preference_the_default_track_and_no_subtitles() {
    let subtitles = [subtitle(3.0, "fre", None, true)];
    let resolution = resolve_media_tracks(None, &bebop(), &subtitles, None);
    assert_eq!((resolution.audio_index, resolution.subtitle_index), (Some(1.0), None));
    assert_eq!(resolve_media_tracks(None, &[], &[], None).audio_index, None);
}

#[test]
fn a_variant_picks_the_track_whose_title_says_it() {
    let titled = |index: f64, title: &str| AudioTrackInfo {
        title: Some(title.to_owned()),
        ..audio(index, "fre")
    };
    let tracks = [audio(1.0, "eng"), titled(2.0, "VFF"), titled(3.0, "Québécois")];
    let index =
        |code: &str| resolve_media_tracks(Some(&pref(Some(code), None, "none")), &tracks, &[], None).audio_index;
    assert_eq!(index("fre-vfq"), Some(3.0));
    assert_eq!(index("fre-vff"), Some(2.0));
    // Une variante que rien ne dit : la première piste de la langue.
    assert_eq!(index("fre-vfi"), Some(2.0));
    assert_eq!(index("ger-vff"), Some(1.0));
}

#[test]
fn forced_subtitles_follow_the_preferred_language_then_the_audio_then_any() {
    let subtitles = [
        subtitle(3.0, "eng", Some("English (Forced)"), false),
        subtitle(4.0, "fre", None, true),
        subtitle(5.0, "fre", Some("Complets"), false),
    ];
    let index = |audio_lang: Option<&str>, subtitle_lang: Option<&str>| {
        resolve_media_tracks(
            Some(&pref(audio_lang, subtitle_lang, "forced")),
            &bebop(),
            &subtitles,
            None,
        )
        .subtitle_index
    };
    assert_eq!(index(None, Some("eng")), Some(3.0));
    // Sans langue de sous-titres : celle de la piste audio choisie (ici « fra »).
    assert_eq!(index(None, None), Some(4.0));
    // Ni l'une ni l'autre n'a de forcée : n'importe laquelle.
    assert_eq!(index(Some("jpn"), Some("ger")), Some(3.0));
}

#[test]
fn the_other_modes_need_a_subtitle_language() {
    let subtitles = [
        subtitle(3.0, "fre", None, true),
        subtitle(4.0, "fre", Some("Signs & Songs"), false),
        subtitle(5.0, "fre", Some("Complets"), false),
    ];
    let index = |subtitle_lang: Option<&str>, mode: &str| {
        resolve_media_tracks(Some(&pref(None, subtitle_lang, mode)), &bebop(), &subtitles, None).subtitle_index
    };
    assert_eq!(index(Some("fre"), "always"), Some(4.0));
    assert_eq!(index(Some("fre"), "signs"), Some(4.0));
    assert_eq!(index(Some("fre"), "none"), None);
    assert_eq!(index(None, "always"), None);
    // Un mode inconnu ne prend aucune branche.
    assert_eq!(index(Some("fre"), "FORCED"), None);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OriginalInput {
    tracks: Vec<AudioTrackInfo>,
    original_language: Option<String>,
}

#[test]
fn the_original_track_is_that_of_the_typescript() {
    let cases = parity::load::<OriginalInput, Option<f64>>("playback/tracks.originalAudioIndex.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            original_audio_index(&case.input.tracks, case.input.original_language.as_deref()),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveInput {
    pref: Option<TrackLibraryPreference>,
    audio_tracks: Vec<AudioTrackInfo>,
    subtitle_tracks: Vec<SubtitleTrackInfo>,
    original_language: Option<String>,
}

fn assert_resolution(file: &str, at_least: usize) {
    let cases = parity::load::<ResolveInput, TrackResolution>(file);
    assert!(cases.len() >= at_least, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let resolution = resolve_media_tracks(
            input.pref.as_ref(),
            &input.audio_tracks,
            &input.subtitle_tracks,
            input.original_language.as_deref(),
        );
        assert_eq!(resolution, case.expected, "{}", case.name);
    }
}

#[test]
fn the_audio_track_is_that_of_the_typescript() {
    assert_resolution("playback/tracks.resolveAudio.cases.json", 300);
}

#[test]
fn the_subtitle_track_is_that_of_the_typescript() {
    assert_resolution("playback/tracks.resolveSubtitles.cases.json", 300);
}

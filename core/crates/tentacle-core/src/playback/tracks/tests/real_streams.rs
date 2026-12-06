//! VFF ≠ VFQ et « forcés uniquement » sur de VRAIS relevés (retours du 06/12) : les `MediaStreams`
//! d'un Jellyfin 10.11 et la liste des pistes de mpv 0.41 pour neuf MKV de banc
//! (`core/parity/playback/tracks.realStreams.cases.json`, mêmes cas côté TypeScript :
//! `packages/shared/src/preferences.realStreams.test.ts`).
//!
//! Jellyfin dit « fra » pour toute piste française ; mpv lit la langue ÉTENDUE du MKV (« fr-FR »,
//! « fr-CA »). La règle commune choisit l'index de Jellyfin (VFF, la forcée) ; le bureau le relie
//! ensuite à la piste de mpv, à l'ouverture (par le rang) puis à la première image (par la langue) :
//! la seconde liaison rebasculait sur la VFQ ou sur les sous-titres complets.

use serde::Deserialize;
use serde_json::Value;

use crate::parity;
use crate::playback::tracks::native::{
    NativeTrack, SourceTrack, SubtitleSwitch, find_native_track, open_tracks, subtitle_switch,
};
use crate::playback::tracks::{
    AudioTrackInfo, LocalSubtitlePick, LocalTrack, SubtitleTrackInfo, TrackLibraryPreference, local_track_pick,
    resolve_media_tracks,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    pref: TrackLibraryPreference,
    media_streams: Vec<Value>,
    mpv_tracks: Vec<MpvTrack>,
}

#[derive(Deserialize)]
struct MpvTrack {
    #[serde(rename = "type")]
    kind: String,
    id: String,
    lang: Option<String>,
    title: Option<String>,
    forced: bool,
    default: bool,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Expected {
    audio_index: Option<f64>,
    audio_id: Option<String>,
    subtitle_index: Option<f64>,
    subtitle_id: Option<String>,
}

fn text(stream: &Value, key: &str) -> Option<String> {
    stream
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn flag(stream: &Value, key: &str) -> Option<bool> {
    stream.get(key).and_then(Value::as_bool)
}

fn of_type<'a>(input: &'a Input, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    input
        .media_streams
        .iter()
        .filter(move |stream| text(stream, "Type").as_deref() == Some(kind))
}

fn index(stream: &Value) -> f64 {
    stream["Index"].as_f64().expect("Index")
}

/// Le titre envoyé à la règle, comme `opening.rs` (et `useServerTrackPrefs`) : `Title` puis `DisplayTitle`.
fn title(stream: &Value) -> Option<String> {
    let joined = [text(stream, "Title"), text(stream, "DisplayTitle")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    (!joined.is_empty()).then_some(joined)
}

fn source(input: &Input, kind: &str) -> Vec<SourceTrack> {
    of_type(input, kind)
        .map(|stream| SourceTrack {
            index: index(stream),
            lang: text(stream, "Language"),
            external: flag(stream, "IsExternal") == Some(true),
            codec: text(stream, "Codec"),
        })
        .collect()
}

fn mpv<'a>(input: &'a Input, kind: &'a str) -> impl Iterator<Item = &'a MpvTrack> {
    input.mpv_tracks.iter().filter(move |track| track.kind == kind)
}

fn native(input: &Input, kind: &str) -> Vec<NativeTrack> {
    mpv(input, kind)
        .map(|track| NativeTrack {
            id: track.id.clone(),
            lang: track.lang.clone(),
        })
        .collect()
}

fn local(input: &Input, kind: &str) -> Vec<LocalTrack> {
    mpv(input, kind)
        .map(|track| LocalTrack {
            id: track.id.clone(),
            lang: track.lang.clone(),
            title: track.title.clone(),
            forced: track.forced,
            default: track.default,
        })
        .collect()
}

fn native_id(switch: SubtitleSwitch) -> Option<String> {
    match switch {
        SubtitleSwitch::Native { id } => Some(id),
        SubtitleSwitch::Off => None,
        other => panic!("sous-titre attendu dans le fichier, pas {other:?}"),
    }
}

fn cases() -> Vec<parity::Case<Input, Expected>> {
    let cases = parity::load::<Input, Expected>("playback/tracks.realStreams.cases.json");
    assert_eq!(cases.len(), 36, "neuf fichiers × quatre préférences");
    cases
}

/// EN LIGNE : la règle commune choisit l'index de Jellyfin, et la piste que mpv joue est la même à
/// l'ouverture (rang) et après la première image (langue) — celle que le web obtient de Jellyfin.
#[test]
fn online_the_player_plays_the_track_the_rule_chose() {
    let mut wrong = Vec::new();
    for case in cases() {
        let input = &case.input;
        let audio: Vec<AudioTrackInfo> = of_type(input, "Audio")
            .map(|stream| AudioTrackInfo {
                index: index(stream),
                language: text(stream, "Language"),
                is_default: flag(stream, "IsDefault"),
                title: title(stream),
                is_original: None,
            })
            .collect();
        let subtitles: Vec<SubtitleTrackInfo> = of_type(input, "Subtitle")
            .map(|stream| SubtitleTrackInfo {
                index: index(stream),
                language: text(stream, "Language"),
                is_forced: flag(stream, "IsForced"),
                title: title(stream),
            })
            .collect();
        let chosen = resolve_media_tracks(Some(&input.pref), &audio, &subtitles, None);
        let (audio_source, subtitle_source) = (source(input, "Audio"), source(input, "Subtitle"));
        let (audio_native, subtitle_native) = (native(input, "audio"), native(input, "sub"));
        let opened = open_tracks(
            true,
            chosen.audio_index,
            chosen.subtitle_index,
            &audio_source,
            &subtitle_source,
        );
        let settled = Expected {
            audio_index: chosen.audio_index,
            audio_id: chosen
                .audio_index
                .and_then(|at| find_native_track(at, &audio_source, &audio_native)),
            subtitle_index: chosen.subtitle_index,
            subtitle_id: native_id(subtitle_switch(
                true,
                chosen.subtitle_index,
                &subtitle_source,
                &subtitle_native,
                true,
            )),
        };
        if settled != case.expected {
            wrong.push(format!("{} — après la première image : {settled:?}", case.name));
        }
        if (opened.audio.clone(), native_id(opened.subtitle.clone()))
            != (case.expected.audio_id.clone(), case.expected.subtitle_id.clone())
        {
            wrong.push(format!("{} — à l'ouverture : {opened:?}", case.name));
        }
    }
    assert!(wrong.is_empty(), "{} cas faux :\n{}", wrong.len(), wrong.join("\n"));
}

/// HORS LIGNE (titre gardé) : la même règle sur ce que mpv liste, langues sans leur région
/// (`baseLang`, comme `useLocalPlaybackTracks`) — mêmes pistes qu'en ligne.
#[test]
fn a_kept_title_plays_the_same_tracks() {
    let mut wrong = Vec::new();
    for case in cases() {
        let input = &case.input;
        let pick = local_track_pick(Some(&input.pref), &local(input, "audio"), &local(input, "sub"), &[]);
        let subtitle = match pick.subtitle {
            LocalSubtitlePick::Native { id } => Some(id),
            LocalSubtitlePick::Off => None,
            other => panic!("{} : {other:?}", case.name),
        };
        if (pick.audio.clone(), subtitle.clone()) != (case.expected.audio_id.clone(), case.expected.subtitle_id.clone())
        {
            wrong.push(format!(
                "{} : audio {:?}, sous-titres {subtitle:?}",
                case.name, pick.audio
            ));
        }
    }
    assert!(wrong.is_empty(), "{} cas faux :\n{}", wrong.len(), wrong.join("\n"));
}

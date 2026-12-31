//! LES PISTES DE mpv dans les mots de la séance, et l'inverse. mpv les numérote par sorte, à partir de 1 ; un sous-titre
//! ajouté se reconnaît à son adresse, celle que le moteur a donnée.

use super::native::{PlayerNativeOrder, PlayerNativeTrack};
use super::order::{PlayerSubtitle, PlayerSubtitleFile};
use super::report::{PlayerListedTrack, PlayerTracks};
use crate::playback::js_number::js_number_string;
use crate::playback::quality::js_decode_uri_component;

/// Le même fichier, écrit en adresse d'un côté, en chemin de l'autre.
fn bare(address: &str) -> String {
    let path = address.strip_prefix("file://").unwrap_or(address);
    js_decode_uri_component(path).unwrap_or_else(|_| path.to_owned())
}

fn file_of<'a>(track: &PlayerNativeTrack, files: &'a [PlayerSubtitleFile]) -> Option<&'a PlayerSubtitleFile> {
    let name = bare(track.external_filename.as_deref().filter(|_| track.external)?);
    files.iter().find(|file| bare(&file.url) == name)
}

fn listed(track: &PlayerNativeTrack, files: &[PlayerSubtitleFile]) -> PlayerListedTrack {
    PlayerListedTrack {
        id: js_number_string(track.id),
        language: track.lang.clone(),
        title: track.title.clone(),
        codec: track.codec.clone(),
        forced: track.forced,
        default: track.default,
        file: file_of(track, files).map(|file| file.key.clone()),
    }
}

pub(super) fn tracks_of(
    tracks: &[PlayerNativeTrack],
    files: &[PlayerSubtitleFile],
    width: Option<f64>,
) -> PlayerTracks {
    let sorted = |sort: &'static str| tracks.iter().filter(move |track| track.sort == sort);
    let reading = sorted("sub").find(|track| track.selected);
    PlayerTracks {
        audio: sorted("audio").map(|track| listed(track, files)).collect(),
        subtitles: sorted("sub").map(|track| listed(track, files)).collect(),
        audio_on: sorted("audio")
            .find(|track| track.selected)
            .map(|track| js_number_string(track.id)),
        subtitle_on: match reading {
            None => PlayerSubtitle::Off,
            Some(track) => match file_of(track, files) {
                Some(file) => PlayerSubtitle::File { key: file.key.clone() },
                None => PlayerSubtitle::Track {
                    id: js_number_string(track.id),
                },
            },
        },
        width,
    }
}

/// Ce que mpv doit faire pour montrer ce sous-titre ; `None` : rien, il n'a pas ce fichier.
pub(super) fn subtitle_move(
    subtitle: &PlayerSubtitle,
    tracks: &[PlayerNativeTrack],
    files: &[PlayerSubtitleFile],
) -> Option<PlayerNativeOrder> {
    let key = match subtitle {
        PlayerSubtitle::Off => return Some(PlayerNativeOrder::Subtitle { id: None }),
        PlayerSubtitle::Track { id } => {
            return Some(PlayerNativeOrder::Subtitle {
                id: Some(id.parse().ok()?),
            });
        }
        PlayerSubtitle::File { key } => key,
    };
    let file = files.iter().find(|file| file.key == *key)?;
    let added = tracks
        .iter()
        .find(|track| track.sort == "sub" && file_of(track, files).map(|known| &known.key) == Some(key));
    Some(match added {
        Some(track) => PlayerNativeOrder::Subtitle { id: Some(track.id) },
        None => PlayerNativeOrder::AddSubtitle { url: file.url.clone() },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(sort: &str, id: f64, selected: bool) -> PlayerNativeTrack {
        PlayerNativeTrack {
            id,
            sort: sort.to_owned(),
            selected,
            ..PlayerNativeTrack::default()
        }
    }

    fn added(id: f64, name: &str) -> PlayerNativeTrack {
        PlayerNativeTrack {
            external: true,
            external_filename: Some(name.to_owned()),
            ..track("sub", id, true)
        }
    }

    fn files() -> Vec<PlayerSubtitleFile> {
        vec![PlayerSubtitleFile {
            key: "7".into(),
            url: "file:///films/Le%20film.srt".into(),
            codec: "srt".into(),
            language: Some("fra".into()),
            label: "Français".into(),
            forced: false,
        }]
    }

    #[test]
    fn a_track_beside_is_known_by_its_address_however_it_is_written() {
        let list = [
            track("video", 1.0, true),
            track("audio", 1.0, false),
            track("audio", 2.0, true),
            added(3.0, "/films/Le film.srt"),
        ];
        let tracks = tracks_of(&list, &files(), Some(1920.0));
        assert_eq!((tracks.audio.len(), tracks.audio_on.as_deref()), (2, Some("2")));
        assert_eq!(tracks.subtitles[0].file.as_deref(), Some("7"));
        assert_eq!(tracks.subtitle_on, PlayerSubtitle::File { key: "7".into() });
    }

    #[test]
    fn a_track_of_the_film_is_shown_and_a_file_is_added_once() {
        let file = PlayerSubtitle::File { key: "7".into() };
        let show = |id| Some(PlayerNativeOrder::Subtitle { id });
        assert_eq!(subtitle_move(&PlayerSubtitle::Off, &[], &files()), show(None));
        let second = PlayerSubtitle::Track { id: "2".into() };
        assert_eq!(subtitle_move(&second, &[], &files()), show(Some(2.0)));
        let add = PlayerNativeOrder::AddSubtitle {
            url: "file:///films/Le%20film.srt".into(),
        };
        assert_eq!(subtitle_move(&file, &[], &files()), Some(add));
        let there = [added(3.0, "/films/Le film.srt")];
        assert_eq!(subtitle_move(&file, &there, &files()), show(Some(3.0)));
        assert_eq!(subtitle_move(&file, &there, &[]), None);
    }
}

//! LES PISTES D'UN TÉLÉPHONE, en deux lignes : la langue, puis ce qui la précise dans la langue de l'app (« Dolby Digital+ ·
//! 5.1 · Par défaut »). La même règle que pour un titre gardé (`kept_tracks`). Le bureau garde sa ligne à lui
//! (`WatchTrack.line`, « FR · AC3 »).

use std::rc::Rc;

use super::setup::{PlayerDevice, PlayerSetup, PlayerTrackWords};
use crate::playback::tracks::{TrackLine, TrackWords, describe_track};
use crate::playback::watch::{WatchItem, WatchTrack};

/// Les mots des drapeaux, donnés par l'app.
pub(super) fn flag_words(words: &PlayerTrackWords) -> TrackWords {
    TrackWords {
        default: words.default.clone(),
        forced: words.forced.clone(),
        external: words.external.clone(),
    }
}

/// Le titre, ses pistes dites pour cet appareil.
pub(super) fn with_track_lines(watch: Rc<WatchItem>, setup: &PlayerSetup) -> Rc<WatchItem> {
    if !matches!(setup.device, PlayerDevice::Mobile { .. }) {
        return watch;
    }
    let words = flag_words(&setup.words);
    let mut watch = WatchItem::clone(&watch);
    say(&mut watch.audio_tracks, &words, &setup.words.fallback);
    say(&mut watch.subtitle_tracks, &words, &setup.words.fallback);
    Rc::new(watch)
}

fn say(tracks: &mut [WatchTrack], words: &TrackWords, fallback: &str) {
    for (rank, track) in tracks.iter_mut().enumerate() {
        track.line = Some(match &track.label {
            Some(label) => {
                let line = describe_track(label, words);
                TrackLine {
                    title: line.title,
                    meta: line.detail,
                }
            }
            None => TrackLine {
                title: fallback.replace("{{index}}", &(rank + 1).to_string()),
                meta: None,
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_says_its_language_then_what_it_is_or_its_rank() {
        let words = TrackWords {
            default: "Par défaut".into(),
            forced: "Forcé".into(),
            external: "Externe".into(),
        };
        let track = |label: Option<&str>| WatchTrack {
            index: 1.0,
            label: label.map(str::to_owned),
            line: None,
            language: None,
            codec: None,
            external: false,
            forced: false,
            default: false,
            url: None,
            native_url: None,
        };
        let mut tracks = [track(Some("Français - Dolby Digital+ - 5.1 - Default")), track(None)];
        say(&mut tracks, &words, "Piste {{index}}");
        let said: Vec<_> = tracks
            .iter()
            .filter_map(|track| track.line.clone())
            .map(|line| (line.title, line.meta))
            .collect();
        assert_eq!(
            said,
            [
                (
                    "Français".to_owned(),
                    Some("Dolby Digital+ · 5.1 · Par défaut".to_owned())
                ),
                ("Piste 2".to_owned(), None),
            ]
        );
    }
}

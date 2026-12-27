//! UN CHOIX DE PISTE FAIT À LA MAIN se retient pour ce titre (`accounts::library_prefs::item_choice`) : des langues,
//! jamais des numéros. Les pistes prises d'office (la préférence du compte, une salle) n'en sont pas un. Le bureau ne le
//! fait pas encore : il garde « pour toute la série », dans son menu.

use super::seat::Seat;
use crate::accounts::library_prefs::remember_item_tracks;
use crate::playback::tracks::{TrackMediaStream, item_track_choice_from_streams};
use crate::playback::watch::WatchTrack;

fn streams(kind: &str, tracks: &[WatchTrack]) -> Vec<TrackMediaStream> {
    let said = |track: &WatchTrack| {
        let line = track.line.as_ref();
        let title = line.map(|line| {
            [Some(line.title.as_str()), line.meta.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ")
        });
        track.label.clone().or(title)
    };
    tracks
        .iter()
        .map(|track| TrackMediaStream {
            kind: Some(kind.to_owned()),
            index: Some(track.index),
            language: track.language.clone(),
            title: None,
            display_title: said(track),
            is_forced: Some(track.forced),
        })
        .collect()
}

impl Seat {
    /// `audio`, `subtitle` : ce qu'on vient de choisir ; l'autre reste celle qu'on entend, ou qu'on lit.
    pub(super) fn remember_tracks(&self, audio: Option<f64>, subtitle: Option<Option<f64>>) {
        let choice = self.with(|session| {
            let watch = session.watch().filter(|_| session.on_a_phone())?;
            let kept = session.kept.as_ref().map(|_| &session.kept_menu);
            let (voices, texts) = match kept {
                Some(menu) => (&menu.audio, &menu.subtitles),
                None => (&watch.audio_tracks, &watch.subtitle_tracks),
            };
            let (heard, read) = match kept {
                Some(menu) => (menu.audio_on, menu.subtitle_on),
                None => (session.audio, session.subtitle),
            };
            let mut all = streams("Audio", voices);
            all.extend(streams("Subtitle", texts));
            let audio = audio.or(heard).unwrap_or(-1.0);
            let choice = item_track_choice_from_streams(&all, audio, subtitle.unwrap_or(read));
            Some((watch.item_id.clone(), choice))
        });
        let Some((item_id, choice)) = choice.flatten() else {
            return;
        };
        let context = self.context.clone();
        self.spawn(async move { remember_item_tracks(&context, &item_id, choice).await });
    }
}

//! LE MENU D'UN TITRE GARDÉ. Rien n'a été négocié avec le serveur : les pistes sont celles que le lecteur a listées dans
//! le fichier, nommées par le moteur, et leur rang sert de numéro. Un choix s'applique dans le lecteur, sans réseau.

use gpui::{App, Context};
use tentacle_client::{PlaybackTrackLine, PlaybackWatchTrack};
use tentacle_core::offline::rules::local_playback::{
    OfflineLocalTrackInput, format_local_track_label, parse_side_car_file_name,
};
use tentacle_core::playback::tracks::{TrackWords, describe_track};
use tentacle_gpui_kit::{i18n, t};

use super::watch::WatchSession;
use crate::contract::{PlayerTrack, SubtitleChoice};

/// Les pistes d'un fichier gardé, et celles qu'on entend et qu'on lit.
pub struct LocalTracks {
    pub audio: Vec<PlaybackWatchTrack>,
    pub subtitles: Vec<PlaybackWatchTrack>,
    pub audio_on: Option<f64>,
    pub subtitle_on: Option<f64>,
    /// Une version allégée, plutôt que le fichier d'origine.
    pub light: bool,
    /// La largeur de l'image, dès que le lecteur la connaît.
    pub width: Option<u32>,
}

/// Ce qu'on sait d'une piste, dit comme celles du serveur.
fn told(rank: usize, input: OfflineLocalTrackInput, words: &TrackWords) -> PlaybackWatchTrack {
    let fallback = t!("player:trackFallback", index = rank + 1);
    let label = format_local_track_label(&input, i18n::current_lang().code(), &fallback);
    // La langue d'abord, ce qui la précise dessous : le moteur sépare par un cadratin ce qu'il a trouvé dans le titre.
    let line = describe_track(&label.replace(" — ", " - "), words);
    PlaybackWatchTrack {
        index: rank as f64,
        label: None,
        line: Some(PlaybackTrackLine {
            title: line.title,
            meta: line.detail,
        }),
        language: input.lang,
        codec: input.codec,
        external: false,
        forced: input.forced == Some(true),
        default: false,
        url: None,
        native_url: None,
    }
}

/// Une piste DU fichier.
fn inside(track: &PlayerTrack) -> OfflineLocalTrackInput {
    OfflineLocalTrackInput {
        lang: track.language.clone(),
        title: track.title.clone(),
        codec: track.codec.clone(),
        forced: Some(track.forced),
        sdh: None,
    }
}

/// Un sous-titre gardé À CÔTÉ du fichier : son nom dit sa langue et ses drapeaux.
fn beside(file_name: &str) -> OfflineLocalTrackInput {
    match parse_side_car_file_name(file_name) {
        Some(told) => OfflineLocalTrackInput {
            lang: Some(told.lang),
            title: None,
            codec: Some(told.format),
            forced: Some(told.forced),
            sdh: Some(told.sdh),
        },
        None => OfflineLocalTrackInput {
            title: Some(file_name.to_owned()),
            ..OfflineLocalTrackInput::default()
        },
    }
}

/// Les sous-titres à choisir : ceux du fichier, puis ceux gardés à côté — le lecteur ne liste ceux-là qu'une fois choisis.
fn subtitles(tracks: &[PlayerTrack], files: &[&str]) -> Vec<(SubtitleChoice, OfflineLocalTrackInput)> {
    let own = tracks.iter().filter(|track| track.external_key.is_none());
    let own = own.map(|track| (SubtitleChoice::Embedded(track.id.clone()), inside(track)));
    let files = files.iter().enumerate();
    // La clé que `load_local` leur donne : leur rang parmi ceux du titre.
    own.chain(files.map(|(rank, name)| (SubtitleChoice::External(format!("local-{rank}")), beside(name))))
        .collect()
}

impl WatchSession {
    fn local_subtitles(&self, cx: &App) -> Option<Vec<(SubtitleChoice, OfflineLocalTrackInput)>> {
        let source = self.local.as_ref()?;
        let files: Vec<&str> = source
            .subtitle_files
            .iter()
            .map(|file| file.file_name.as_str())
            .collect();
        Some(subtitles(&self.player.read(cx).state().subtitle_tracks, &files))
    }

    /// Le menu d'un titre gardé ; `None` : cette lecture vient du serveur.
    pub fn local_tracks(&self, cx: &App) -> Option<LocalTracks> {
        let source = self.local.as_ref()?;
        let subtitles = self.local_subtitles(cx)?;
        let state = self.player.read(cx).state();
        let words = TrackWords {
            default: t!("player:panels.trackDefault"),
            forced: t!("player:panels.trackForced"),
            external: t!("player:panels.trackExternal"),
        };
        let audio = state.audio_tracks.iter();
        let audio_on = audio
            .clone()
            .position(|track| Some(&track.id) == state.current_audio.as_ref());
        let subtitle_on = subtitles
            .iter()
            .position(|(choice, _)| *choice == state.current_subtitle);
        Some(LocalTracks {
            audio: audio
                .enumerate()
                .map(|(rank, track)| told(rank, inside(track), &words))
                .collect(),
            subtitles: (subtitles.into_iter().enumerate())
                .map(|(rank, (_, input))| told(rank, input, &words))
                .collect(),
            audio_on: audio_on.map(|rank| rank as f64),
            subtitle_on: subtitle_on.map(|rank| rank as f64),
            light: source.variant.as_str() == "light",
            width: state.video.as_ref().map(|video| video.width),
        })
    }

    pub(super) fn choose_local_audio(&mut self, rank: f64, cx: &mut Context<Self>) {
        let player = self.player.read(cx);
        if let Some(track) = player.state().audio_tracks.get(rank as usize) {
            player.select_audio(track.id.clone());
        }
        cx.notify();
    }

    pub(super) fn show_local_subtitle(&mut self, rank: Option<f64>, cx: &mut Context<Self>) {
        let choice = match rank {
            None => Some(SubtitleChoice::Off),
            Some(rank) => self.local_subtitles(cx).and_then(|all| {
                let chosen = all.into_iter().nth(rank as usize)?;
                Some(chosen.0)
            }),
        };
        if let Some(choice) = choice {
            self.player.update(cx, |player, _| player.select_subtitle(choice));
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{PlayerTrackId, PlayerTrackKind};

    fn track(id: &str, language: &str, title: Option<&str>, external_key: Option<&str>) -> PlayerTrack {
        PlayerTrack {
            id: PlayerTrackId(id.into()),
            kind: PlayerTrackKind::Subtitle,
            container_index: None,
            language: Some(language.into()),
            title: title.map(Into::into),
            codec: Some("subrip".into()),
            channels: None,
            default: false,
            forced: false,
            external_key: external_key.map(Into::into),
        }
    }

    fn line(input: OfflineLocalTrackInput) -> (String, Option<String>) {
        let words = TrackWords {
            default: "Par défaut".into(),
            forced: "Forcé".into(),
            external: "Externe".into(),
        };
        let line = told(0, input, &words).line;
        line.map(|line| (line.title, line.meta)).unwrap_or_default()
    }

    #[test]
    fn a_kept_track_is_told_like_the_servers() {
        let inside = inside(&track("1", "fre", Some("Forced"), None));
        assert_eq!(line(inside), ("Français".into(), Some("Forcé · SRT".into())));
        assert_eq!(line(beside("7-ger.srt")), ("Allemand".into(), Some("SRT".into())));
        assert_eq!(line(beside("à moi.srt")).0, "à moi.srt");
    }

    #[test]
    fn a_subtitle_kept_beside_the_file_is_offered_before_it_is_loaded_and_only_once_after() {
        let own = track("1", "fre", None, None);
        let wanted = [
            SubtitleChoice::Embedded(PlayerTrackId("1".into())),
            SubtitleChoice::External("local-0".into()),
        ];
        let loaded = track("2", "ger", None, Some("local-0"));
        for listed in [vec![own.clone()], vec![own, loaded]] {
            let choices: Vec<_> = subtitles(&listed, &["7-ger.srt"])
                .into_iter()
                .map(|(choice, _)| choice)
                .collect();
            assert_eq!(choices, wanted);
        }
    }
}

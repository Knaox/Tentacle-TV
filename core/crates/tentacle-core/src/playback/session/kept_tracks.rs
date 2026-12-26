//! LES PISTES D'UN TITRE GARDÉ. Rien n'a été négocié avec le serveur : ce sont celles que le lecteur a listées dans le
//! fichier, nommées comme celles du serveur, et leur RANG sert de numéro. Un choix s'applique dans le lecteur, sans
//! réseau. À l'ouverture, la préférence du compte — la copie de l'appareil, gestes faits hors ligne compris — en
//! choisit une ; rien n'est renvoyé au lecteur si c'est déjà la bonne.

use super::kept::file_key;
use super::order::{PlayerAudioPick, PlayerOrder, PlayerSubtitle};
use super::report::PlayerListedTrack;
use super::seat::Seat;
use super::setup::PlayerTrackWords;
use super::state::Session;
use super::view::PlayerKept;
use crate::accounts::library_prefs::{KeptTitle, local_tracks};
use crate::offline::engine::local_playback::OfflineLocalSource;
use crate::offline::rules::local_playback::{
    OfflineLocalTrackInput, format_local_track_label, parse_side_car_file_name,
};
use crate::playback::tracks::{LocalSubtitlePick, LocalTrack, TrackLine, TrackWords, describe_track};
use crate::playback::watch::WatchTrack;

/// Une piste DU fichier.
fn inside(track: &PlayerListedTrack) -> OfflineLocalTrackInput {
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

/// Ce qu'on sait d'une piste, dit comme celles du serveur.
fn named(rank: usize, input: OfflineLocalTrackInput, locale: &str, words: &PlayerTrackWords) -> WatchTrack {
    let fallback = words.fallback.replace("{{index}}", &(rank + 1).to_string());
    let label = format_local_track_label(&input, locale, &fallback);
    let flags = TrackWords {
        default: words.default.clone(),
        forced: words.forced.clone(),
        external: words.external.clone(),
    };
    // La langue d'abord, ce qui la précise dessous : la règle sépare par un cadratin ce qu'elle a trouvé dans le titre.
    let line = describe_track(&label.replace(" — ", " - "), &flags);
    WatchTrack {
        index: rank as f64,
        label: None,
        line: Some(TrackLine {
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

/// Les sous-titres à choisir : ceux du fichier, puis ceux gardés à côté — le lecteur ne liste ceux-là qu'une fois
/// choisis.
fn subtitles(
    listed: &[PlayerListedTrack],
    source: &OfflineLocalSource,
) -> Vec<(PlayerSubtitle, OfflineLocalTrackInput)> {
    let own = listed.iter().filter(|track| track.file.is_none());
    let own = own.map(|track| (PlayerSubtitle::Track { id: track.id.clone() }, inside(track)));
    let files = source.subtitle_files.iter().enumerate();
    own.chain(files.map(|(rank, file)| (PlayerSubtitle::File { key: file_key(rank) }, beside(&file.file_name))))
        .collect()
}

/// Les pistes internes, pour la règle des préférences.
fn for_preference(tracks: &[PlayerListedTrack]) -> Vec<LocalTrack> {
    let own = tracks.iter().filter(|track| track.file.is_none());
    own.map(|track| LocalTrack {
        id: track.id.clone(),
        lang: track.language.clone(),
        title: track.title.clone(),
        forced: track.forced,
        default: track.default,
    })
    .collect()
}

/// Le sous-titre que la préférence choisit ; `None` : rien à changer.
fn preferred_subtitle(pick: &LocalSubtitlePick, source: &OfflineLocalSource) -> Option<PlayerSubtitle> {
    match pick {
        LocalSubtitlePick::Keep => None,
        LocalSubtitlePick::Off => Some(PlayerSubtitle::Off),
        LocalSubtitlePick::Native { id } => Some(PlayerSubtitle::Track { id: id.clone() }),
        LocalSubtitlePick::SideCar { file_name } => {
            let rank = source
                .subtitle_files
                .iter()
                .position(|file| &file.file_name == file_name);
            rank.map(|rank| PlayerSubtitle::File { key: file_key(rank) })
        }
    }
}

fn audio_order(id: &str) -> PlayerOrder {
    PlayerOrder::Audio {
        pick: PlayerAudioPick {
            index: None,
            id: Some(id.to_owned()),
            position: None,
        },
    }
}

impl Session {
    /// Le menu d'un titre gardé, tel que le lecteur vient de lister ses pistes.
    pub fn list_kept_tracks(&mut self) {
        let Some(source) = self.kept.clone() else { return };
        let (locale, words) = (&self.setup.locale, &self.setup.words);
        let audio = &self.tracks.audio;
        let subtitles = subtitles(&self.tracks.subtitles, &source);
        let rank_on = |rank: Option<usize>| rank.map(|rank| rank as f64);
        self.kept_menu = PlayerKept {
            light: source.variant.as_str() == "light",
            width: self.tracks.width,
            audio_on: rank_on(
                audio
                    .iter()
                    .position(|track| Some(&track.id) == self.tracks.audio_on.as_ref()),
            ),
            subtitle_on: rank_on(
                subtitles
                    .iter()
                    .position(|(choice, _)| *choice == self.tracks.subtitle_on),
            ),
            audio: audio
                .iter()
                .enumerate()
                .map(|(rank, track)| named(rank, inside(track), locale, words))
                .collect(),
            subtitles: subtitles
                .into_iter()
                .enumerate()
                .map(|(rank, (_, input))| named(rank, input, locale, words))
                .collect(),
        };
    }
}

impl Seat {
    pub(super) fn choose_kept_audio(&self, rank: f64) {
        let order = self.with(|session| {
            let track = session
                .tracks
                .audio
                .iter()
                .enumerate()
                .find(|(at, _)| *at as f64 == rank);
            track.map(|(_, track)| audio_order(&track.id))
        });
        if let Some(order) = order.flatten() {
            self.order(order);
        }
    }

    pub(super) fn show_kept_subtitle(&self, rank: Option<f64>) {
        let choice = self.with(|session| {
            let Some(rank) = rank else {
                return Some(PlayerSubtitle::Off);
            };
            let source = session.kept.clone()?;
            let all = subtitles(&session.tracks.subtitles, &source);
            let chosen = all.into_iter().enumerate().find(|(at, _)| *at as f64 == rank);
            chosen.map(|(_, (choice, _))| choice)
        });
        if let Some(subtitle) = choice.flatten() {
            self.order(PlayerOrder::Subtitle { subtitle });
        }
    }

    /// Une fois la liste des pistes connue, celles que la préférence du compte choisit.
    pub(super) fn settle_kept_tracks(&self) {
        let ready = self.with(|session| {
            let source = session.kept.clone()?;
            let known = session.facts.started || !session.tracks.audio.is_empty();
            if session.settled || !known {
                return None;
            }
            session.settled = true;
            Some((
                session.target.item_id.clone(),
                source,
                session.tracks.clone(),
                session.loads,
            ))
        });
        let Some((item_id, source, tracks, load)) = ready.flatten() else {
            return;
        };
        let seat = self.clone();
        self.spawn(async move {
            let title = KeptTitle {
                item_id: &item_id,
                series_id: source.series_id.as_deref(),
                library_id: source.library_id.as_deref(),
            };
            let side_cars: Vec<String> = source
                .subtitle_files
                .iter()
                .map(|file| file.file_name.clone())
                .collect();
            let (audio, subtitles) = (for_preference(&tracks.audio), for_preference(&tracks.subtitles));
            let pick = local_tracks(&seat.context, title, &audio, &subtitles, &side_cars).await;
            log::info!("[hors ligne] pistes du titre gardé selon la préférence : {pick:?}");
            let on = seat.with(|session| (session.loads == load).then(|| session.tracks.clone()));
            let Some(on) = on.flatten() else { return };
            if let Some(id) = pick.audio.filter(|id| on.audio_on.as_ref() != Some(id)) {
                seat.order(audio_order(&id));
            }
            if let Some(subtitle) =
                preferred_subtitle(&pick.subtitle, &source).filter(|wanted| *wanted != on.subtitle_on)
            {
                seat.order(PlayerOrder::Subtitle { subtitle });
            }
        });
    }
}

#[cfg(test)]
#[path = "kept_tracks_tests.rs"]
mod tests;

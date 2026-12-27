//! LE FLUX REMIS AU LECTEUR, à partir de ce que Jellyfin a accepté : où il commence, ses pistes, ce qu'il doit charger
//! avant de partir.

use serde_json::Value;

use super::link::start_reserve;
use super::order::{PlayerAudioPick, PlayerEngine, PlayerLoad, PlayerStreamKind, PlayerSubtitle, PlayerSubtitleFile};
use super::state::Session;
use crate::playback::engines::seek_landing::initial_backoff_s;
use crate::playback::js_number::js_number_string;
use crate::playback::open::PlaybackOpening;
use crate::playback::tracks::native::{NativeOpenTracks, SourceTrack, SubtitleSwitch, open_tracks};
use crate::playback::watch::{WatchItem, WatchTrack};

/// Le recul d'un saut sur un flux converti, quand on regarde seul (secondes) : l'image clé voisine est à trois secondes
/// au plus. En groupe, douze (`seek_landing`) : la salle recale au quarantième de seconde.
pub(super) const SOLO_BACKOFF_S: f64 = 5.0;
/// Une reprise vise un peu avant : elle tombe sur l'image clé qui suit.
const RESUME_LEAD_S: f64 = 2.5;

/// Les pistes d'un titre, telles que les règles du lecteur les lisent.
pub(super) fn source_tracks(tracks: &[WatchTrack]) -> Vec<SourceTrack> {
    tracks
        .iter()
        .map(|track| SourceTrack {
            index: track.index,
            lang: track.language.clone(),
            external: track.external,
            codec: track.codec.clone(),
        })
        .collect()
}

/// Le sous-titre est une IMAGE (PGS, VOBSUB…) : il entre dans la négociation — Jellyfin le laisse au lecteur en lecture
/// directe, l'incruste s'il convertit.
pub(super) fn image_subtitle(watch: &WatchItem, index: Option<f64>) -> Option<f64> {
    let track = watch.subtitle_tracks.iter().find(|track| Some(track.index) == index)?;
    track.native_url.is_none().then_some(track.index)
}

/// Ce que le lecteur doit montrer pour une décision du moteur ; `None` : ne rien changer.
pub(super) fn subtitle_of(switch: &SubtitleSwitch) -> Option<PlayerSubtitle> {
    match switch {
        SubtitleSwitch::Off | SubtitleSwitch::BurnIn { .. } => Some(PlayerSubtitle::Off),
        SubtitleSwitch::Native { id } => Some(PlayerSubtitle::Track { id: id.clone() }),
        SubtitleSwitch::External { index, .. } => Some(PlayerSubtitle::File { key: key_of(*index) }),
        SubtitleSwitch::Wait => None,
    }
}

/// Le sous-titre que l'app dessine par-dessus le lecteur du système : un texte, jamais une image (gravée au serveur).
pub(super) fn drawn_subtitle(watch: &WatchItem, index: Option<f64>) -> PlayerSubtitle {
    let track = watch.subtitle_tracks.iter().find(|track| Some(track.index) == index);
    match track.filter(|track| track.native_url.is_some()) {
        Some(track) => PlayerSubtitle::File {
            key: key_of(track.index),
        },
        None => PlayerSubtitle::Off,
    }
}

fn key_of(index: f64) -> String {
    js_number_string(index)
}

/// Les sous-titres TEXTE du titre, en fichiers à part : au format d'origine pour mpv, en WebVTT pour l'app qui les
/// dessine. Le lecteur ne charge que celui qu'on choisit (une image n'a pas d'adresse).
fn subtitle_files(watch: &WatchItem, engine: PlayerEngine) -> Vec<PlayerSubtitleFile> {
    let text = watch.subtitle_tracks.iter();
    text.filter_map(|track| {
        let (url, codec) = match engine {
            PlayerEngine::Mpv => (track.native_url.clone()?, track.codec.clone().unwrap_or_default()),
            PlayerEngine::System | PlayerEngine::Cast => {
                track.native_url.as_ref()?;
                (track.url.clone()?, "vtt".to_owned())
            }
        };
        Some(PlayerSubtitleFile {
            key: key_of(track.index),
            url,
            codec,
            language: track.language.clone(),
            label: track.label.clone().unwrap_or_default(),
            forced: track.forced,
        })
    })
    .collect()
}

/// Le débit TOTAL du flux ouvert, en bits/s : celui de la source en lecture directe ; une conversion ne dépasse ni son
/// palier ni la source (une image copiée garde le débit de la source). `None` : Jellyfin ne l'a pas dit.
pub(super) fn stream_bitrate(opening: &PlaybackOpening) -> Option<f64> {
    let positive = |bps: &f64| bps.is_finite() && *bps > 0.0;
    // ⚠️ `Bitrate` : la casse de `MediaSource` dans l'API de Jellyfin.
    let source = opening.media_source.get("Bitrate").and_then(Value::as_f64);
    let source = source.filter(positive);
    if opening.is_direct_play {
        return source;
    }
    match (opening.requested_bps.filter(positive), source) {
        (Some(asked), Some(source)) => Some(asked.min(source)),
        (asked, source) => asked.or(source),
    }
}

/// La piste audio voulue, des trois façons dont un lecteur la désigne.
fn audio_pick(
    watch: &WatchItem,
    direct: bool,
    index: Option<f64>,
    tracks: &NativeOpenTracks,
) -> Option<PlayerAudioPick> {
    let position = if direct {
        watch.audio_tracks.iter().position(|track| Some(track.index) == index)
    } else {
        // Un flux converti ne porte que la piste demandée.
        Some(0)
    };
    let id = tracks.audio.clone();
    (id.is_some() || position.is_some()).then(|| PlayerAudioPick {
        index,
        id,
        position: position.and_then(|at| u32::try_from(at).ok()),
    })
}

/// Un flux négocié, prêt à partir.
pub(super) struct Handing<'a> {
    pub watch: &'a WatchItem,
    pub opening: &'a PlaybackOpening,
    /// Où commencer, au temps du film.
    pub start: f64,
    pub engine: PlayerEngine,
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
    /// Le débit connu de ce lien.
    pub known: Option<f64>,
    pub reopening: bool,
}

/// Une REPRISE seule, sur un flux converti, n'a pas à tomber à l'image près : sans recul, mpv ne demande qu'un segment
/// au lieu de cinq, qu'il fallait attendre, décoder et jeter — deux à trois secondes et demie avant la première image.
/// Rend le départ, le recul de cette ouverture, et celui à remettre une fois le film parti.
fn landing(start: f64, converted: bool, exact: bool) -> (f64, f64, Option<f64>) {
    if converted && !exact {
        ((start - RESUME_LEAD_S).max(0.0), 0.0, Some(SOLO_BACKOFF_S))
    } else {
        (start, initial_backoff_s(converted), None)
    }
}

impl Session {
    /// Sur un téléphone, un flux rouvert en pause (autre qualité, autre piste) y reste : personne n'a demandé à repartir.
    fn stays_paused(&self, reopening: bool) -> bool {
        let phone = matches!(self.setup.device, super::setup::PlayerDevice::Mobile { .. });
        phone && reopening && self.facts.started && self.facts.paused
    }

    /// Le flux à remettre au lecteur, et ce que la séance en retient.
    pub fn load_of(&mut self, handing: Handing<'_>) -> PlayerLoad {
        let Handing {
            watch, opening, engine, ..
        } = handing;
        let direct = opening.is_direct_play;
        let tracks = open_tracks(
            direct,
            handing.audio,
            handing.subtitle,
            &source_tracks(&watch.audio_tracks),
            &source_tracks(&watch.subtitle_tracks),
        );
        let subtitle = match engine {
            PlayerEngine::Mpv => subtitle_of(&tracks.subtitle).unwrap_or_default(),
            PlayerEngine::System | PlayerEngine::Cast => drawn_subtitle(watch, handing.subtitle),
        };
        // En groupe, chaque saut tombe à l'image près ; le lecteur du système, lui, sait sauter seul.
        let exact = self.in_group || engine != PlayerEngine::Mpv;
        let (start, backoff, after) = landing(handing.start, !direct, exact);
        // Le temps d'un flux HLS de Jellyfin est celui du FILM ; seul un lecteur mobile retranche un départ que
        // Jellyfin aurait posé dans la conversion.
        let offset = match self.setup.device {
            super::setup::PlayerDevice::Desktop => 0.0,
            super::setup::PlayerDevice::Mobile { .. } => opening.transcode_start_seconds,
        };
        let film_bps = stream_bitrate(opening);
        let paced = film_bps.filter(|_| !self.in_group);
        let reserve = start_reserve(handing.known, paced);
        self.aside.opens(paced, reserve);
        self.engine.backoff_after = after;
        self.prepared = !direct;
        self.settled = false;
        self.loads += 1;
        PlayerLoad {
            load: self.loads,
            engine,
            kind: if direct {
                PlayerStreamKind::File
            } else {
                PlayerStreamKind::Hls
            },
            url: opening.stream_url.clone(),
            reopening: handing.reopening,
            start_seconds: (start - offset).max(0.0),
            offset_seconds: offset,
            start_paused: std::mem::take(&mut self.join_paused) || self.stays_paused(handing.reopening),
            audio: audio_pick(watch, direct, handing.audio, &tracks),
            subtitle,
            files: subtitle_files(watch, engine),
            duration_seconds: watch.runtime_seconds,
            title: watch.title.clone(),
            subtitle_line: watch.episode_line.clone(),
            poster_url: watch.poster_url.clone(),
            bitrate: film_bps,
            reserve_seconds: Some(reserve),
            seek_backoff_seconds: backoff,
            content_type: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resume_alone_on_a_converted_film_asks_for_one_segment() {
        assert_eq!(landing(600.0, true, false), (597.5, 0.0, Some(SOLO_BACKOFF_S)));
        assert_eq!(landing(0.0, true, false).0, 0.0);
    }

    #[test]
    fn a_room_and_a_direct_file_keep_their_exact_landing() {
        assert_eq!(landing(600.0, true, true), (600.0, 12.0, None));
        assert_eq!(landing(600.0, false, false), (600.0, 0.0, None));
    }
}

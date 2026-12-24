//! L'OUVERTURE d'une séance : où elle en est, et le flux ouvert par le moteur traduit en demande
//! pour le lecteur.

use tentacle_client::{NativeOpenTracks, PlaybackOpenFailure, PlaybackOpening, PlaybackWatchItem};

use crate::contract::{LoadRequest, PlayerTrackId, StreamKind};

use super::engine::Failure;
use super::native_tracks::{choice_of, native_files};

/// Où en est l'ouverture.
#[derive(Clone, Debug)]
pub enum Opening {
    /// Le titre ou son flux se préparent.
    Pending,
    /// Le flux est passé au lecteur (le suivi, lui, est au moteur).
    Ready,
    /// Jellyfin ou les droits disent non : l'écran le dit.
    Refused(PlaybackOpenFailure),
    /// Le moteur a refusé (code d'une liste fermée).
    Failed(Failure),
}

/// Passe le flux ouvert au lecteur, les pistes du lecteur natif posées dès l'ouverture.
pub(super) fn load_request(
    watch: &PlaybackWatchItem,
    opening: &PlaybackOpening,
    start: f64,
    native: Option<&NativeOpenTracks>,
) -> LoadRequest {
    LoadRequest {
        url: opening.stream_url.clone(),
        kind: if opening.is_direct_play {
            StreamKind::Progressive
        } else {
            StreamKind::Hls
        },
        // Le temps d'un flux HLS de Jellyfin est celui du FILM : on part de la reprise elle-même.
        start_seconds: start,
        start_paused: false,
        audio: native.and_then(|tracks| tracks.audio.clone()).map(PlayerTrackId),
        subtitle: native
            .and_then(|tracks| choice_of(&tracks.subtitle))
            .unwrap_or_default(),
        external_subtitles: native_files(watch),
        headers: Vec::new(),
        known_duration_seconds: watch.runtime_seconds,
        title: watch.title.clone(),
        subtitle_line: watch.episode_line.clone(),
        poster_url: watch.poster_url.clone(),
        // La réserve arrière du lecteur, comptée d'après le débit de CE flux ; le recul du démuxeur qui
        // fait atterrir un seek exact sur un HLS (12 s), zéro en lecture directe (`seek_landing`).
        engine_options: crate::video::open_options(stream_bitrate(opening), !opening.is_direct_play),
    }
}

/// Le recul d'un saut sur un flux transcodé, quand on regarde seul (secondes) : l'image clé voisine est à trois
/// secondes au plus. En groupe, douze (`seek_landing`) : la salle recale au quarantième de seconde.
const SOLO_BACKOFF_S: f64 = 5.0;
/// Une reprise vise un peu avant : elle tombe sur l'image clé qui suit.
const RESUME_LEAD_S: f64 = 2.5;

/// Une REPRISE seule, sur un flux transcodé, n'a pas à tomber à l'image près : sans recul, mpv ne demande qu'un
/// segment au lieu de cinq, qu'il fallait attendre, décoder et jeter — deux à trois secondes et demie avant la
/// première image. Rend le recul à remettre une fois le film parti (`None` : rien n'a changé).
pub(super) fn lighten_resume(load: &mut LoadRequest, in_group: bool) -> Option<f64> {
    use tentacle_core::playback::engines::seek_landing::BACKOFF_OPTION;
    if load.kind != StreamKind::Hls || in_group {
        return None;
    }
    for (_, value) in load
        .engine_options
        .iter_mut()
        .filter(|(name, _)| name == BACKOFF_OPTION)
    {
        *value = "0".to_owned();
    }
    load.start_seconds = (load.start_seconds - RESUME_LEAD_S).max(0.0);
    Some(SOLO_BACKOFF_S)
}

/// Le débit TOTAL du flux ouvert, en bit/s : celui de la source en lecture directe ; un
/// transcodage ne dépasse ni son palier ni la source (une image copiée garde le débit de la
/// source). `None` : Jellyfin ne l'a pas dit.
pub(super) fn stream_bitrate(opening: &PlaybackOpening) -> Option<f64> {
    let positive = |bps: f64| bps.is_finite() && bps > 0.0;
    // ⚠️ `Bitrate` : la casse de `MediaSource` dans l'API de Jellyfin.
    let source = opening
        .media_source
        .get("Bitrate")
        .and_then(serde_json::Value::as_f64)
        .filter(|bps| positive(*bps));
    if opening.is_direct_play {
        return source;
    }
    match (opening.requested_bps.filter(|bps| positive(*bps)), source) {
        (Some(asked), Some(source)) => Some(asked.min(source)),
        (asked, source) => asked.or(source),
    }
}

/// Une étape de l'ouverture dans la trace du lecteur (`TENTACLE_VIDEO_TRACE`) : le temps de chaque
/// attente entre l'arrivée sur la route et la première image (D-3). Inerte sans la trace.
pub(super) fn step(name: &'static str) {
    crate::video::mpv::trace::line("open", || serde_json::json!({ "step": name }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(kind: StreamKind, start: f64) -> LoadRequest {
        LoadRequest {
            kind,
            start_seconds: start,
            engine_options: crate::video::open_options(None, kind == StreamKind::Hls),
            ..LoadRequest::default()
        }
    }

    fn backoff(load: &LoadRequest) -> &str {
        let option = load.engine_options.iter().find(|(name, _)| name.contains("hr-seek"));
        option.map_or("", |(_, value)| value)
    }

    #[test]
    fn a_resume_alone_on_a_transcoded_film_asks_for_one_segment() {
        let mut alone = load(StreamKind::Hls, 600.0);
        assert_eq!(backoff(&alone), "12");
        assert_eq!(lighten_resume(&mut alone, false), Some(SOLO_BACKOFF_S));
        assert_eq!((backoff(&alone), alone.start_seconds), ("0", 597.5));
        let mut start = load(StreamKind::Hls, 0.0);
        lighten_resume(&mut start, false);
        assert_eq!(start.start_seconds, 0.0);
    }

    #[test]
    fn a_room_and_a_direct_file_keep_their_exact_landing() {
        let mut room = load(StreamKind::Hls, 600.0);
        assert_eq!(lighten_resume(&mut room, true), None);
        assert_eq!((backoff(&room), room.start_seconds), ("12", 600.0));
        let mut file = load(StreamKind::Progressive, 600.0);
        assert_eq!(lighten_resume(&mut file, false), None);
        assert_eq!(file.start_seconds, 600.0);
    }
}

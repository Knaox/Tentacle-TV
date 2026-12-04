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

/// Le débit TOTAL du flux ouvert, en bit/s : celui de la source en lecture directe ; un
/// transcodage ne dépasse ni son palier ni la source (une image copiée garde le débit de la
/// source). `None` : Jellyfin ne l'a pas dit.
fn stream_bitrate(opening: &PlaybackOpening) -> Option<f64> {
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

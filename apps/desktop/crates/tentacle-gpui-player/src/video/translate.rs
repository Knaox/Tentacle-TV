//! Les propriétés de mpv, traduites dans l'état du `PlayerPort` — des FAITS, aucune règle :
//! position, pause, cache, pistes, paramètres vidéo (le verdict HDR est au moteur Tentacle).
//! Pur : testé sans mpv (`translate_tests.rs`).

use crate::contract::{
    ColorParams, PlayerNotice, PlayerState, PlayerTrack, PlayerTrackId, PlayerTrackKind, SubtitleChoice, TimeRange,
    VideoParams,
};

use super::mpv::Node;

/// Les propriétés suivies, dans l'ordre de leur observation.
pub const OBSERVED: &[&str] = &[
    "time-pos",
    "duration",
    "pause",
    "paused-for-cache",
    "seeking",
    "eof-reached",
    "speed",
    "volume",
    "mute",
    "track-list",
    "aid",
    "sid",
    "video-params",
    "video-target-params",
    "video-codec",
    "hwdec-current",
    "container-fps",
    "demuxer-cache-state",
    // Linux : la taille à laquelle mpv REND — le PiP y attend son changement (`pip_swap.rs`).
    #[cfg(target_os = "linux")]
    "osd-dimensions",
];

/// Applique une propriété ; rend l'avis ponctuel qu'elle porte, s'il y en a un.
/// `externals` : (adresse du fichier, clé du moteur) des sous-titres ajoutés par `sub-add`.
pub fn apply(
    state: &mut PlayerState,
    name: &str,
    value: &Node,
    externals: &[(String, String)],
) -> Option<PlayerNotice> {
    let load_id = state.load_id;
    match name {
        // Une position « indisponible » (le fichier s'ouvre) n'efface pas celle qu'on tient :
        // la reprise dite à l'ouverture, puis la dernière position connue.
        "time-pos" => {
            if let Some(position) = value.as_f64() {
                state.position_seconds = Some(position);
            }
        }
        "duration" => {
            if let Some(d) = value.as_f64().filter(|d| *d > 0.0) {
                state.duration_seconds = Some(d);
            }
        }
        "pause" => {
            let paused = matches!(value, Node::Flag(true));
            if paused != state.paused {
                state.paused = paused;
                return Some(PlayerNotice::PlayStateChanged { load_id, paused });
            }
        }
        "paused-for-cache" => state.buffering = matches!(value, Node::Flag(true)),
        "seeking" => state.seeking = matches!(value, Node::Flag(true)),
        "speed" => state.rate = value.as_f64().unwrap_or(1.0),
        "volume" => state.volume = (value.as_f64().unwrap_or(100.0) / 100.0).clamp(0.0, 1.0),
        "mute" => state.muted = matches!(value, Node::Flag(true)),
        "track-list" => {
            let (audio, subs) = tracks(value, externals);
            if audio != state.audio_tracks || subs != state.subtitle_tracks {
                state.audio_tracks = audio;
                state.subtitle_tracks = subs;
                // Un fichier à part se sélectionne en se chargeant : son `sid` peut arriver
                // AVANT la liste qui dit que c'est lui — le sous-titre courant se relit ici.
                if let SubtitleChoice::Embedded(id) = &state.current_subtitle {
                    let key = state.subtitle_tracks.iter().find(|t| t.id == *id);
                    if let Some(key) = key.and_then(|t| t.external_key.clone()) {
                        state.current_subtitle = SubtitleChoice::External(key);
                    }
                }
                return Some(PlayerNotice::TracksChanged { load_id });
            }
        }
        "aid" => state.current_audio = track_id(value),
        "sid" => state.current_subtitle = subtitle(value, &state.subtitle_tracks),
        "video-params" => video_mut(state).map_or((), |v| source(v, value)),
        "video-target-params" => {
            if let Some(v) = video_mut(state) {
                v.target = color(value);
            }
        }
        "video-codec" => {
            if let (Some(v), Node::Str(s)) = (video_mut(state), value) {
                v.codec = Some(s.split_whitespace().next().unwrap_or(s).to_lowercase());
            }
        }
        "hwdec-current" => {
            if let (Some(v), Node::Str(s)) = (video_mut(state), value) {
                v.hardware_decoding = Some(!s.is_empty() && s != "no");
                v.decoder = Some(s.to_owned());
            }
        }
        "container-fps" => {
            if let Some(v) = video_mut(state) {
                v.fps = value.as_f64();
            }
        }
        "demuxer-cache-state" => {
            state.buffered = ranges(value);
            state.input_bps = value.f64("raw-input-rate").unwrap_or(0.0).max(0.0) * 8.0;
        }
        _ => {}
    }
    None
}

/// Le bloc vidéo de l'état, créé à la première propriété vidéo.
fn video_mut(state: &mut PlayerState) -> Option<&mut VideoParams> {
    Some(state.video.get_or_insert_with(VideoParams::default))
}

fn source(v: &mut VideoParams, value: &Node) {
    if let Some(w) = value.f64("w").or_else(|| value.f64("dw")) {
        v.width = w as u32;
    }
    if let Some(h) = value.f64("h").or_else(|| value.f64("dh")) {
        v.height = h as u32;
    }
    if let Some(c) = color(value) {
        v.source = c;
    }
}

/// Primaires, transfert, pic, Dolby Vision — les noms de mpv, tels quels.
pub fn color(value: &Node) -> Option<ColorParams> {
    if !matches!(value, Node::Map(_)) {
        return None;
    }
    Some(ColorParams {
        primaries: value.str("primaries"),
        transfer: value.str("gamma"),
        signal_peak: value.f64("sig-peak"),
        dolby_vision: value.str("colormatrix").map(|m| m == "dolbyvision"),
    })
}

fn track_id(value: &Node) -> Option<PlayerTrackId> {
    match value {
        Node::Int(i) => Some(PlayerTrackId(i.to_string())),
        Node::Str(s) if s != "no" && s != "auto" => Some(PlayerTrackId(s.clone())),
        _ => None,
    }
}

fn subtitle(value: &Node, tracks: &[PlayerTrack]) -> SubtitleChoice {
    let Some(id) = track_id(value) else {
        return SubtitleChoice::Off;
    };
    match tracks.iter().find(|t| t.id == id).and_then(|t| t.external_key.clone()) {
        Some(key) => SubtitleChoice::External(key),
        None => SubtitleChoice::Embedded(id),
    }
}

fn tracks(value: &Node, externals: &[(String, String)]) -> (Vec<PlayerTrack>, Vec<PlayerTrack>) {
    let (mut audio, mut subs) = (Vec::new(), Vec::new());
    for t in value.items() {
        let kind = match t.str("type").as_deref() {
            Some("audio") => PlayerTrackKind::Audio,
            Some("sub") => PlayerTrackKind::Subtitle,
            _ => continue,
        };
        let Some(id) = t.get("id").and_then(Node::as_i64) else {
            continue;
        };
        let external_key = t.str("external-filename").and_then(|file| {
            externals
                .iter()
                .find(|(url, _)| *url == file)
                .map(|(_, key)| key.clone())
        });
        let track = PlayerTrack {
            id: PlayerTrackId(id.to_string()),
            kind,
            container_index: t.get("ff-index").and_then(Node::as_i64),
            language: t.str("lang"),
            title: t.str("title"),
            codec: t.str("codec"),
            channels: t.get("demux-channel-count").and_then(Node::as_i64).map(|c| c as u32),
            default: t.flag("default").unwrap_or(false),
            forced: t.flag("forced").unwrap_or(false),
            external_key,
        };
        match kind {
            PlayerTrackKind::Audio => audio.push(track),
            PlayerTrackKind::Subtitle => subs.push(track),
        }
    }
    (audio, subs)
}

fn ranges(value: &Node) -> Vec<TimeRange> {
    let Some(list) = value.get("seekable-ranges") else {
        return Vec::new();
    };
    list.items()
        .iter()
        .filter_map(|r| {
            Some(TimeRange {
                start: r.f64("start")?,
                end: r.f64("end")?,
            })
        })
        .collect()
}

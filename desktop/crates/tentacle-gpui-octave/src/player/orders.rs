//! Les ORDRES du moteur Tentacle (`OctaveEngineCommand`, JSON) traduits pour le port audio —
//! repris tels quels de l'hôte Dioxus (`tentacle-screens-octave/src/player/host.rs`).

use serde_json::Value;

use crate::audio::port::{AudioCommand, AudioSource};

fn source_of(value: &Value) -> Option<AudioSource> {
    // La copie GARDÉE sur l'appareil (bureau) : son fichier, revérifié par le moteur hors ligne — sans en-tête.
    if let Some(local) = value
        .pointer("/kept/localUri")
        .and_then(Value::as_str)
        .filter(|local| !local.is_empty())
    {
        return Some(AudioSource {
            url: local.to_owned(),
            headers: Vec::new(),
        });
    }
    let url = value.get("url")?.as_str()?.to_owned();
    let headers = value
        .get("headers")
        .and_then(Value::as_array)
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|pair| Some((pair.get(0)?.as_str()?.to_owned(), pair.get(1)?.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    Some(AudioSource { url, headers })
}

fn key_of(value: Option<&Value>) -> Option<String> {
    Some(value?.get("key")?.as_str()?.to_owned())
}

/// Un ordre du moteur Tentacle (`OctaveEngineCommand`) → l'ordre du port.
pub fn command_of(command: &Value) -> Option<AudioCommand> {
    let number = |name: &str| command.get(name).and_then(Value::as_f64);
    Some(match command.get("command")?.as_str()? {
        "play" => AudioCommand::Play {
            track_key: key_of(command.get("track"))?,
            source: source_of(command.get("source")?)?,
            start_ms: number("startMs").unwrap_or(0.0),
        },
        "setNext" => AudioCommand::SetNext {
            next: key_of(command.get("track")).zip(command.get("source").and_then(source_of)),
            crossfade_ms: number("crossfadeMs").unwrap_or(0.0),
        },
        "pause" => AudioCommand::Pause,
        "resume" => AudioCommand::Resume,
        "stop" => AudioCommand::Stop,
        "seek" => AudioCommand::Seek {
            position_ms: number("positionMs")?,
        },
        "setVolume" => AudioCommand::SetVolume {
            volume: number("volume")?,
        },
        "setMuted" => AudioCommand::SetMuted {
            muted: command.get("muted")?.as_bool()?,
        },
        "swapSource" => AudioCommand::SwapSource {
            track_key: command.get("trackKey")?.as_str()?.to_owned(),
            source: source_of(command.get("source")?)?,
        },
        _ => return None,
    })
}

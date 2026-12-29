//! LA DERNIÈRE MAIN sur un ordre avant qu'il parte au lecteur du TÉLÉPHONE (`MusicScope::App`) : ce qu'iPhone et Android
//! calculaient chacun de leur côté, posé une fois ici.
//! - `gain` : le gain linéaire du titre (ReplayGain), et celui du volume, prêts à multiplier ;
//! - un saut dit dans quel titre il va : pendant un fondu, les deux platines jouent ;
//! - un flux direct déjà refusé par ce lecteur passe au serveur, avec ses en-têtes (`fallbackUrl`).

use serde_json::Value;

use super::engine::current_engine_key;
use super::model::EngineCommand;
use crate::context::CoreContext;
use crate::octave::client_fetch::direct_source::{direct_url, through_the_server};
use crate::octave::state::OctaveState;

/// Le plus qu'on remonte un titre trop bas (≈ +9,5 dB). Android ne monte jamais au-delà du volume réglé (`ExoPlayer`
/// plafonne à 1) : là, un gain positif ne fait rien.
const MAX_GAIN: f64 = 3.0;

/// Le gain LINÉAIRE d'une source : celui de l'album s'il existe, sinon du titre, borné par la crête du même pour ne jamais
/// écrêter. Sans ReplayGain : 1. PUR.
pub fn linear_gain(source: &Value) -> f64 {
    let read = |name: &str| source["replayGain"][name].as_f64();
    let (db, peak) = match read("albumGainDb") {
        Some(db) => (db, read("albumPeak")),
        None => match read("trackGainDb") {
            Some(db) => (db, read("trackPeak")),
            None => return 1.0,
        },
    };
    let gain = 10f64.powf(db / 20.0);
    let without_clipping = match peak {
        Some(peak) if peak > 0.0 => gain.min(1.0 / peak),
        _ => gain,
    };
    without_clipping.clamp(0.0, MAX_GAIN)
}

fn finish(octave: &mut OctaveState, track_key: &str, source: Value) -> Value {
    let book = &mut octave.player.sources;
    let mut source = match direct_url(&source) {
        Some(url) if book.direct_refused(track_key, url) => through_the_server(&source),
        _ => source,
    };
    book.note_direct(track_key, direct_url(&source));
    source["gain"] = Value::from(linear_gain(&source));
    source
}

/// L'ordre, prêt pour lui.
pub fn for_the_phone(context: &CoreContext, command: EngineCommand) -> EngineCommand {
    context.with_state(|octave: &mut OctaveState| match command {
        EngineCommand::Play {
            track,
            source,
            start_ms,
        } => EngineCommand::Play {
            source: finish(octave, track.key(), source),
            track,
            start_ms,
        },
        EngineCommand::SetNext {
            track: Some(track),
            source: Some(source),
            crossfade_ms,
        } => EngineCommand::SetNext {
            source: Some(finish(octave, track.key(), source)),
            track: Some(track),
            crossfade_ms,
        },
        EngineCommand::SwapSource { track_key, source } => EngineCommand::SwapSource {
            source: finish(octave, &track_key, source),
            track_key,
        },
        EngineCommand::Seek { position_ms, .. } => EngineCommand::Seek {
            position_ms,
            track_key: current_engine_key(octave).cloned(),
        },
        EngineCommand::SetVolume { volume, .. } => EngineCommand::SetVolume {
            volume,
            gain: Some(volume.powi(3)),
        },
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::linear_gain;

    fn near(source: serde_json::Value, wanted: f64) {
        let gain = linear_gain(&source);
        assert!((gain - wanted).abs() < 0.001, "{gain} au lieu de {wanted} : {source}");
    }

    #[test]
    fn the_album_first_and_never_a_clipped_peak() {
        near(json!({ "replayGain": null }), 1.0);
        near(json!({}), 1.0);
        near(
            json!({ "replayGain": { "trackGainDb": -6.0, "albumGainDb": null } }),
            0.501,
        );
        near(
            json!({ "replayGain": { "trackGainDb": -6.0, "albumGainDb": -12.0, "trackPeak": 1.0, "albumPeak": 1.0 } }),
            0.251,
        );
        near(json!({ "replayGain": { "trackGainDb": 6.0, "trackPeak": 0.8 } }), 1.25);
        near(json!({ "replayGain": { "trackGainDb": 20.0 } }), 3.0);
        near(json!({ "replayGain": { "albumGainDb": 6.0, "trackPeak": 0.5 } }), 1.995);
    }
}

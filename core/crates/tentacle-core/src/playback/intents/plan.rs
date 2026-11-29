//! Sur la porte : les moteurs et le plan de flux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::engines::{self, EngineCapabilities, HdrOverride, WebDecodeProbe};
use crate::playback::plan::{
    self, StreamPlan, StreamPlanInput, TranscodeTarget, TranscodingProfile, TranscodingProfileOptions,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackPlanIntent {
    /// Un moteur partagé (`mpv`, `avplayer`, `exoplayer`, `safe`), avec les
    /// plages HDR que l'appareil a déclarées.
    #[serde(rename = "engine")]
    Engine {
        name: String,
        #[serde(default)]
        #[ts(optional)]
        hdr: Option<HdrOverride>,
    },
    /// Le moteur du lecteur web sans codecs propriétaires, d'après sa sonde.
    #[serde(rename = "openWebEngine")]
    OpenWebEngine { probe: WebDecodeProbe },
    /// Ce qu'on demande à Jellyfin pour ce moteur, cette piste et ce palier.
    #[serde(rename = "planStream")]
    PlanStream(StreamPlanInput),
    /// Les profils de transcodage d'un `DeviceProfile`.
    #[serde(rename = "transcodingProfiles")]
    TranscodingProfiles {
        engine: EngineCapabilities,
        #[serde(default)]
        #[ts(optional)]
        options: Option<TranscodingProfileOptions>,
    },
    /// Le budget d'un débit total : image, son, définition.
    #[serde(rename = "transcodeTarget", rename_all = "camelCase")]
    TranscodeTarget {
        total_bitrate: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        height: Option<f64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        copied_audio_bitrate: Option<f64>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackPlanAnswer {
    #[serde(rename = "engine")]
    Engine(EngineCapabilities),
    /// `null` : un navigateur ordinaire, ou rien que Jellyfin sache produire.
    #[serde(rename = "openWebEngine")]
    OpenWebEngine(Option<EngineCapabilities>),
    #[serde(rename = "planStream")]
    PlanStream(StreamPlan),
    #[serde(rename = "transcodingProfiles")]
    TranscodingProfiles(Vec<TranscodingProfile>),
    #[serde(rename = "transcodeTarget")]
    TranscodeTarget(TranscodeTarget),
}

/// Le moteur demandé n'est pas un moteur partagé.
const UNKNOWN_ENGINE: Refusal = Refusal("unknown_engine");

pub fn handle(intent: PlaybackPlanIntent) -> Result<PlaybackPlanAnswer, Refusal> {
    Ok(match intent {
        PlaybackPlanIntent::Engine { name, hdr } => {
            let engine = engines::shared_engine(&name).ok_or(UNKNOWN_ENGINE)?;
            PlaybackPlanAnswer::Engine(match hdr {
                Some(hdr) => engines::with_hdr(&engine, hdr),
                None => engine,
            })
        }
        PlaybackPlanIntent::OpenWebEngine { probe } => {
            PlaybackPlanAnswer::OpenWebEngine(engines::open_web_engine(probe))
        }
        PlaybackPlanIntent::PlanStream(input) => PlaybackPlanAnswer::PlanStream(plan::plan_stream(&input)),
        PlaybackPlanIntent::TranscodingProfiles { engine, options } => PlaybackPlanAnswer::TranscodingProfiles(
            plan::engine_transcoding_profiles(&engine, &options.unwrap_or_default()),
        ),
        PlaybackPlanIntent::TranscodeTarget {
            total_bitrate,
            height,
            copied_audio_bitrate,
        } => PlaybackPlanAnswer::TranscodeTarget(plan::transcode_target(total_bitrate, height, copied_audio_bitrate)),
    })
}

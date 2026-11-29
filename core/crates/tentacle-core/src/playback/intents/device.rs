//! Sur la porte : l'appareil — son profil relevé, les moteurs qui en
//! découlent, le verdict de lecture, le mode Lite, la garde de mpv, Cast.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::device::{
    self, CastDeviceProfile, DeviceMediaProfile, DevicePlaybackInput, DevicePlaybackVerdict, ExoBufferPolicy,
    LitePlaybackPolicy, LitePlaybackTier, MpvDecoderInput, MpvDecoderVerdict,
};
use crate::playback::engines::EngineCapabilities;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackDeviceIntent {
    /// Le profil relevé par le module natif, lu tel qu'il arrive ; `null`
    /// s'il ne se lit pas (version inconnue, forme inattendue).
    #[serde(rename = "deviceProfile")]
    DeviceProfile {
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// Les moteurs de CET appareil ; sans profil, ceux d'avant.
    #[serde(rename = "deviceEngines")]
    DeviceEngines {
        #[serde(default)]
        #[ts(optional = nullable)]
        profile: Option<Box<DeviceMediaProfile>>,
    },
    /// Comment ce titre se lit sur cet appareil : direct, ou converti — jamais
    /// le décodage logiciel d'une image.
    #[serde(rename = "devicePlaybackVerdict")]
    DevicePlaybackVerdict(Box<DevicePlaybackInput>),
    /// Ce que le niveau de l'appareil règle (tampons, plafonds, options de mpv).
    #[serde(rename = "litePolicy")]
    LitePolicy { tier: LitePlaybackTier },
    /// mpv garde-t-il la lecture, ou la rend-il à ExoPlayer ?
    #[serde(rename = "mpvDecoderVerdict")]
    MpvDecoderVerdict(MpvDecoderInput),
    /// Le profil d'appareil d'un récepteur Google Cast.
    #[serde(rename = "castProfile", rename_all = "camelCase")]
    CastProfile {
        #[serde(default)]
        #[ts(optional = nullable)]
        max_bitrate: Option<f64>,
    },
}

/// Les deux moteurs d'un appareil Android.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceEngines {
    pub exoplayer: EngineCapabilities,
    pub mpv: EngineCapabilities,
}

/// Ce qu'un niveau règle ; `null` là où le niveau normal ne change rien.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LitePolicy {
    pub playback: Option<LitePlaybackPolicy>,
    pub exo_buffer: Option<ExoBufferPolicy>,
    /// Les propriétés de mpv à poser APRÈS celles d'avant (noms de mpv, jamais renommés).
    pub mpv_options: Vec<(String, String)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackDeviceAnswer {
    #[serde(rename = "deviceProfile")]
    DeviceProfile(Option<Box<DeviceMediaProfile>>),
    #[serde(rename = "deviceEngines")]
    DeviceEngines(Box<DeviceEngines>),
    #[serde(rename = "devicePlaybackVerdict")]
    DevicePlaybackVerdict(Box<DevicePlaybackVerdict>),
    #[serde(rename = "litePolicy")]
    LitePolicy(Box<LitePolicy>),
    #[serde(rename = "mpvDecoderVerdict")]
    MpvDecoderVerdict(MpvDecoderVerdict),
    #[serde(rename = "castProfile")]
    CastProfile(Box<CastDeviceProfile>),
}

pub fn handle(intent: PlaybackDeviceIntent) -> Result<PlaybackDeviceAnswer, Refusal> {
    Ok(match intent {
        PlaybackDeviceIntent::DeviceProfile { raw } => {
            PlaybackDeviceAnswer::DeviceProfile(device::parse_device_media_profile(&raw).map(Box::new))
        }
        PlaybackDeviceIntent::DeviceEngines { profile } => {
            let profile = profile.as_deref();
            PlaybackDeviceAnswer::DeviceEngines(Box::new(DeviceEngines {
                exoplayer: device::exoplayer_engine_for(profile),
                mpv: device::mpv_engine_for(profile),
            }))
        }
        PlaybackDeviceIntent::DevicePlaybackVerdict(input) => {
            PlaybackDeviceAnswer::DevicePlaybackVerdict(Box::new(device::device_playback_verdict(&input)))
        }
        PlaybackDeviceIntent::LitePolicy { tier } => PlaybackDeviceAnswer::LitePolicy(Box::new(LitePolicy {
            playback: device::lite_playback_policy(tier),
            exo_buffer: device::exo_buffer_policy(tier),
            mpv_options: device::mpv_option_overrides(tier),
        })),
        PlaybackDeviceIntent::MpvDecoderVerdict(input) => {
            PlaybackDeviceAnswer::MpvDecoderVerdict(device::mpv_decoder_verdict(&input))
        }
        PlaybackDeviceIntent::CastProfile { max_bitrate } => {
            PlaybackDeviceAnswer::CastProfile(Box::new(device::build_cast_device_profile(max_bitrate)))
        }
    })
}

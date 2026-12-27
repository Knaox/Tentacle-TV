//! Le PROFIL D'APPAREIL envoyé à Jellyfin (`PlaybackInfo`) : ce que le
//! lecteur lit tel quel, ce qu'il faut lui transcoder, et comment.
//!
//! - `mpv` : le bureau (et tout lecteur mpv) — `build_mpv_device_profile` ;
//! - `browser` : le web, d'après la SONDE que le moteur fait poser au
//!   navigateur (`probe` : les questions ici, les réponses de l'interface) ;
//! - `mobile` : un téléphone, une tablette — le lecteur du système ou l'avancé ;
//! - `blocks` : les briques communes.
//!
//! Portage à l'identique de `apps/web/src/lib/deviceProfile/` et de
//! `hooks/playbackProfile.ts` (l'ancien web, gelé), prouvé par
//! `core/parity/playback/profile.*.cases.json`.

mod blocks;
mod browser;
mod mobile;
mod mpv;
mod probe;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub use browser::{WebProfileOptions, build_browser_device_profile};
pub use mobile::{MobileProfile, build_mobile_device_profile};
pub use mpv::build_mpv_device_profile;
pub use probe::{BrowserCaps, BrowserProbeAnswers, BrowserProbeQuestion, BrowserProbeVia, browser_probe_questions};

use crate::playback::device::{
    DeviceCodecProfile, DeviceDirectPlayProfile, DeviceSubtitleProfile, build_cast_device_profile,
};
use crate::playback::plan::TranscodingProfile;

/// Un `DeviceProfile` de Jellyfin (champs de son API : ils ne se renomment jamais).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct PlaybackDeviceProfile {
    pub max_streaming_bitrate: f64,
    pub max_static_bitrate: f64,
    pub music_streaming_transcoding_bitrate: f64,
    pub direct_play_profiles: Vec<DeviceDirectPlayProfile>,
    pub transcoding_profiles: Vec<TranscodingProfile>,
    pub codec_profiles: Vec<DeviceCodecProfile>,
    pub subtitle_profiles: Vec<DeviceSubtitleProfile>,
}

/// QUI LIT — le profil se construit d'après lui.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackProfileRequest {
    /// mpv (le bureau) : il lit tout.
    Mpv,
    /// Un navigateur, d'après ses réponses à la sonde ; `options` : ce que la
    /// session a perdu en route (MKV muet, rendu PGS en échec).
    Browser {
        probe: BrowserProbeAnswers,
        #[serde(default)]
        #[ts(optional)]
        options: Option<WebProfileOptions>,
    },
    /// Un téléphone ou une tablette, et le lecteur choisi.
    Mobile(MobileProfile),
    /// Une télé (Google Cast), telle que son récepteur par défaut lit.
    Cast,
    /// Un profil construit par l'app elle-même (lecteurs natifs de la TV, dont la règle n'est pas encore au
    /// moteur) — passé tel quel.
    Given {
        #[ts(type = "unknown")]
        profile: Value,
    },
}

/// Le profil à envoyer, en JSON (forme de l'API de Jellyfin). `max_bitrate` :
/// le plafond d'un palier de qualité ; absent, celui du lecteur.
pub fn device_profile_json(request: &PlaybackProfileRequest, max_bitrate: Option<f64>) -> Value {
    let built = match request {
        PlaybackProfileRequest::Mpv => build_mpv_device_profile(max_bitrate),
        PlaybackProfileRequest::Browser { probe, options } => build_browser_device_profile(
            max_bitrate,
            options.unwrap_or_default(),
            &BrowserCaps::from_answers(probe),
        ),
        PlaybackProfileRequest::Mobile(who) => build_mobile_device_profile(max_bitrate, who),
        PlaybackProfileRequest::Cast => {
            return serde_json::to_value(build_cast_device_profile(max_bitrate)).unwrap_or(Value::Null);
        }
        PlaybackProfileRequest::Given { profile } => return given_with_bitrate(profile, max_bitrate),
    };
    serde_json::to_value(built).unwrap_or(Value::Null)
}

/// Un profil donné, son plafond remplacé par celui du palier (comme le faisait
/// chaque app en le reconstruisant).
fn given_with_bitrate(profile: &Value, max_bitrate: Option<f64>) -> Value {
    let mut profile = profile.clone();
    if let (Some(bitrate), Some(object)) = (max_bitrate, profile.as_object_mut()) {
        object.insert("MaxStreamingBitrate".to_owned(), Value::from(bitrate));
    }
    profile
}

/// Les plages dynamiques que le profil ENVOYÉ déclare — lues dans le profil,
/// jamais redemandées à une sonde (`profileRanges`).
pub fn profile_ranges(profile: &Value) -> Vec<String> {
    let codecs = profile.get("CodecProfiles").and_then(Value::as_array);
    for codec in codecs.into_iter().flatten() {
        if codec.get("Type").and_then(Value::as_str) != Some("Video") {
            continue;
        }
        let conditions = codec.get("Conditions").and_then(Value::as_array);
        let range = conditions
            .into_iter()
            .flatten()
            .find(|condition| condition.get("Property").and_then(Value::as_str) == Some("VideoRangeType"));
        if let Some(value) = range
            .and_then(|condition| condition.get("Value"))
            .and_then(Value::as_str)
        {
            return value.split('|').map(str::to_owned).collect();
        }
    }
    Vec::new()
}

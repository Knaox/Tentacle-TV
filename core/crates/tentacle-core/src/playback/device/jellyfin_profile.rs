//! Les morceaux d'un `DeviceProfile` de Jellyfin que les règles de l'appareil
//! écrivent (`types/media.ts`, shared : `ProfileCondition`, `DirectPlayProfile`,
//! `CodecProfile`, `SubtitleProfile`) — seuls les champs écrits. ⚠️ Champs et
//! valeurs sont ceux de l'API de Jellyfin : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum DeviceProfileConditionKind {
    Equals,
    NotEquals,
    LessThanEqual,
    GreaterThanEqual,
    EqualsAny,
}

/// Une condition d'un profil (`ProfileCondition`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct DeviceProfileCondition {
    pub condition: DeviceProfileConditionKind,
    pub property: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_required: Option<bool>,
}

/// Le `Type` d'un profil : `Video`, `Audio`, ou `VideoAudio` (le son d'une vidéo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum DeviceProfileMediaType {
    Video,
    VideoAudio,
    Audio,
}

/// Ce que l'appareil lit tel quel (`DirectPlayProfile`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct DeviceDirectPlayProfile {
    pub container: String,
    #[serde(rename = "Type")]
    pub kind: DeviceProfileMediaType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub video_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub audio_codec: Option<String>,
}

/// Les bornes d'un codec (`CodecProfile`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct DeviceCodecProfile {
    #[serde(rename = "Type")]
    pub kind: DeviceProfileMediaType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub codec: Option<String>,
    pub conditions: Vec<DeviceProfileCondition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum DeviceSubtitleMethod {
    Encode,
    Embed,
    External,
    Hls,
    Drop,
}

/// Comment un format de sous-titre est livré (`SubtitleProfile`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct DeviceSubtitleProfile {
    pub format: String,
    pub method: DeviceSubtitleMethod,
}

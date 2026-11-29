//! L'étiquette d'un flux HEVC dans un conteneur MP4 / MOV, telle
//! qu'AVFoundation la lit — UNE règle pour ses trois lecteurs : AVPlayer sur
//! Apple TV, AVPlayer sur iPhone et iPad, et le `<video>` de Safari.
//!
//! Portage à l'identique de `hevcTag.ts` (shared). `hvc1` range les paramètres
//! du flux (VPS/SPS/PPS) dans l'entrée d'échantillon ; `hev1` les laisse dans
//! le flux. AVFoundation ne lit que la première, et `dvh1`, son pendant Dolby
//! Vision : sous AVPlayer, un `hev1` donne une image NOIRE, le son seul, et
//! AUCUNE erreur — rien ne déclenche le moindre repli (mesuré aux simulateurs
//! tvOS et iOS 26.3). Safari, lui, refuse le `<video>`.
//!
//! Une étiquette INCONNUE (un scan Jellyfin ancien ne la renseigne pas, et
//! Jellyfin 12.1 n'en écrit plus) ne prouve rien : elle ne se lit pas telle
//! quelle non plus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::jellyfin_profile::{DeviceProfileCondition, DeviceProfileConditionKind};
use crate::text::js_trim;

/// Les étiquettes HEVC qu'AVFoundation lit telles quelles.
pub const AV_PLAYER_HEVC_TAGS: [&str; 2] = ["hvc1", "dvh1"];

/// Le flux vidéo, tel que la fiche le décrit (champs de Jellyfin,
/// `MediaStream` de `types/media.ts` : seuls les champs lus par la règle).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct DeviceHevcStream {
    pub codec: Option<String>,
    pub codec_tag: Option<String>,
}

/// L'étiquette se lit-elle telle quelle sous AVFoundation ? La casse et les
/// blancs de Jellyfin ne changent rien.
pub fn av_player_reads_hevc_tag(tag: Option<&str>) -> bool {
    let normalized = js_trim(tag.unwrap_or_default()).to_lowercase();
    AV_PLAYER_HEVC_TAGS.contains(&normalized.as_str())
}

/// Un flux vidéo HEVC qu'AVFoundation n'affichera pas tel quel : étiqueté
/// `hev1`, `dvhe` ou d'une étiquette inconnue. Un autre codec n'est pas
/// concerné.
pub fn hevc_tag_unreadable(stream: Option<&DeviceHevcStream>) -> bool {
    let codec = stream.and_then(|stream| stream.codec.as_deref()).unwrap_or_default();
    let codec = js_trim(codec).to_lowercase();
    if codec != "hevc" && codec != "h265" {
        return false;
    }
    !av_player_reads_hevc_tag(stream.and_then(|stream| stream.codec_tag.as_deref()))
}

/// La même règle, dite au serveur : la condition du profil HEVC d'un lecteur
/// AVFoundation (profil tvOS, lecteur système iOS, Safari).
///
/// Jellyfin (sources de 10.11 et de 12) ne donne plus en lecture directe un
/// HEVC dont l'étiquette manque à la liste (`VideoCodecTagNotSupported`). Il
/// le sert en HLS fMP4 : la vidéo COPIÉE et ré-étiquetée `hvc1` — un remux,
/// jamais un réencodage (mesuré : `-codec:v:0 copy -tag:v:0 hvc1`).
///
/// `IsRequired: true` : une étiquette INCONNUE ne passe pas non plus, comme
/// dans `av_player_reads_hevc_tag`. Jellyfin 12.1 n'écrit plus `CodecTag` :
/// avec `false`, le `hev1` y repartait en lecture directe — le noir revenait ;
/// avec `true`, tout HEVC en MP4 sans étiquette lisible y est remuxé, l'image
/// copiée. Jamais de noir.
pub fn av_player_hevc_tag_condition() -> DeviceProfileCondition {
    DeviceProfileCondition {
        condition: DeviceProfileConditionKind::EqualsAny,
        property: "VideoCodecTag".to_owned(),
        value: AV_PLAYER_HEVC_TAGS.join("|"),
        is_required: Some(true),
    }
}

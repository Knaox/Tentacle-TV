//! QUEL LECTEUR lit ce titre sur un téléphone ou une tablette : celui du système, ou l'avancé (libmpv). Décidé AVANT
//! `PlaybackInfo`, d'après les flux du titre : le profil envoyé à Jellyfin est celui du lecteur choisi.
//!
//! Portage à l'identique de `apps/mobile/src/player/engine/engineRouter.ts`. On garde le lecteur du système là où il
//! gagne (AirPlay, Dolby Vision profil 5, Atmos, HDR d'Android) ; l'avancé prend tout ce que le système ne lit pas tel
//! quel. La décision vaut pour la séance, sauf un repli après un échec, et AirPlay.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::hevc_tag::{DeviceHevcStream, hevc_tag_unreadable};
use crate::offline::rules::variants::{
    OfflinePlatformMediaSupport, android_native_support, ios_native_support, supports_token,
};

/// Le réglage « Moteur vidéo » de l'appareil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MobileEngineSetting {
    #[default]
    Auto,
    Native,
    Mpv,
}

/// Les réglages de l'appareil que la décision lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MobileEngineSettings {
    pub setting: MobileEngineSetting,
    /// iOS : laisser le système décoder l'E-AC-3 Atmos.
    pub prefer_system_atmos: bool,
    /// Android : un ASS choisi va au lecteur avancé, qui le rend avec ses styles.
    pub styled_subtitles_via_mpv: bool,
}

impl Default for MobileEngineSettings {
    fn default() -> Self {
        Self {
            setting: MobileEngineSetting::Auto,
            prefer_system_atmos: false,
            styled_subtitles_via_mpv: true,
        }
    }
}

/// Ce que la décision lit de l'appareil et du titre.
#[derive(Clone, Copy, Debug)]
pub struct MobileEngineInput<'a> {
    pub ios: bool,
    pub settings: MobileEngineSettings,
    pub mpv_available: bool,
    pub air_play: bool,
    pub av1_hardware: bool,
    /// `MediaSource.Container`, parfois une liste (« mov,mp4,m4a »).
    pub container: Option<&'a str>,
    /// Les flux de la source (`MediaStreams`), tels que Jellyfin les rend.
    pub streams: &'a [Value],
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
}

fn text<'a>(stream: &'a Value, key: &str) -> &'a str {
    stream.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(stream: &Value, key: &str) -> Option<f64> {
    stream.get(key).and_then(Value::as_f64)
}

fn codec_of(stream: &Value) -> String {
    let codec = text(stream, "Codec").to_lowercase();
    if codec == "h265" { "hevc".to_owned() } else { codec }
}

fn of_type<'a>(streams: &'a [Value], kind: &'static str) -> impl Iterator<Item = &'a Value> {
    streams.iter().filter(move |stream| text(stream, "Type") == kind)
}

fn audio_stream(streams: &[Value], index: Option<f64>) -> Option<&Value> {
    let chosen =
        index.and_then(|index| of_type(streams, "Audio").find(|stream| number(stream, "Index") == Some(index)));
    let default = |stream: &&Value| stream.get("IsDefault").and_then(Value::as_bool) == Some(true);
    chosen
        .or_else(|| of_type(streams, "Audio").find(default))
        .or_else(|| of_type(streams, "Audio").next())
}

/// Dolby Vision profil 5 : une couche de base IPT, sans repli HDR10 — l'avancé la rend violette. Un `VideoRangeType`
/// égal à « DOVI » seul en est le signe quand le profil manque.
fn is_dolby_vision_profile_5(video: &Value) -> bool {
    match number(video, "DvProfile") {
        Some(profile) => profile == 5.0,
        None => text(video, "VideoRangeType").eq_ignore_ascii_case("DOVI"),
    }
}

/// E-AC-3 avec Atmos : Jellyfin le dit dans le titre ou le profil.
fn is_eac3_atmos(audio: &Value) -> bool {
    let told = ["DisplayTitle", "Title", "Profile"].map(|key| text(audio, key).to_lowercase());
    codec_of(audio) == "eac3" && told.iter().any(|text| text.contains("atmos") || text.contains("joc"))
}

fn has(codecs: &[String], codec: &str) -> bool {
    codecs.iter().any(|known| known == codec)
}

fn support_of(ios: bool) -> OfflinePlatformMediaSupport {
    if ios {
        ios_native_support()
    } else {
        android_native_support()
    }
}

/// Le lecteur du système a-t-il une chance de lire ce fichier tel quel ?
pub fn native_media_plausible(ios: bool, container: Option<&str>, streams: &[Value]) -> bool {
    let support = support_of(ios);
    let video = of_type(streams, "Video").next();
    supports_token(&support.containers, container)
        && video.is_none_or(|video| has(&support.video_codecs, &codec_of(video)))
}

fn wants_mpv_on_ios(input: &MobileEngineInput<'_>, support: &OfflinePlatformMediaSupport) -> bool {
    let video = of_type(input.streams, "Video").next();
    let audio = audio_stream(input.streams, input.audio);
    let video_codec = video.map(codec_of).unwrap_or_default();
    if video.is_some_and(is_dolby_vision_profile_5)
        || (input.settings.prefer_system_atmos && audio.is_some_and(is_eac3_atmos))
        // Un AV1 décodé par le processeur viderait la batterie : le système le demande au serveur.
        || (video_codec == "av1" && !input.av1_hardware)
    {
        return false;
    }
    let tagged = video.map(|video| DeviceHevcStream {
        codec: Some(text(video, "Codec").to_owned()),
        codec_tag: video.get("CodecTag").and_then(Value::as_str).map(str::to_owned),
    });
    !supports_token(&support.containers, input.container)
        || (video.is_some() && video_codec != "av1" && !has(&support.video_codecs, &video_codec))
        // Un HEVC qui n'est pas étiqueté `hvc1` s'affiche NOIR sous AVPlayer, sans la moindre erreur.
        || hevc_tag_unreadable(tagged.as_ref())
        // AVPlayer ne décode que le H.264 8 bits.
        || (video_codec == "h264" && video.and_then(|video| number(video, "BitDepth")).unwrap_or(8.0) > 8.0)
        || audio.is_some_and(|audio| !has(&support.audio_codecs, &codec_of(audio)))
        || subtitle_codec(input).is_some_and(|codec| !has(&support.subtitle_codecs, &codec))
}

fn subtitle_codec(input: &MobileEngineInput<'_>) -> Option<String> {
    let index = input.subtitle?;
    of_type(input.streams, "Subtitle")
        .find(|stream| number(stream, "Index") == Some(index))
        .map(codec_of)
}

fn wants_mpv_on_android(input: &MobileEngineInput<'_>, support: &OfflinePlatformMediaSupport) -> bool {
    let video = of_type(input.streams, "Video").next();
    let audio = audio_stream(input.streams, input.audio);
    let styled = |codec: &str| input.settings.styled_subtitles_via_mpv && (codec == "ass" || codec == "ssa");
    !supports_token(&support.containers, input.container)
        || video.is_some_and(|video| !has(&support.video_codecs, &codec_of(video)))
        || audio.is_some_and(|audio| !has(&support.audio_codecs, &codec_of(audio)))
        || subtitle_codec(input).is_some_and(|codec| styled(&codec) || !has(&support.subtitle_codecs, &codec))
}

/// Le lecteur AVANCÉ lit-il ce titre ? Faux : celui du système.
pub fn mobile_plays_with_mpv(input: &MobileEngineInput<'_>) -> bool {
    // AirPlay l'emporte sur tout réglage : l'avancé ne diffuse pas.
    if !input.mpv_available || input.air_play {
        return false;
    }
    match input.settings.setting {
        MobileEngineSetting::Native => false,
        MobileEngineSetting::Mpv => true,
        MobileEngineSetting::Auto if input.ios => wants_mpv_on_ios(input, &support_of(true)),
        MobileEngineSetting::Auto => wants_mpv_on_android(input, &support_of(false)),
    }
}

#[cfg(test)]
#[path = "tests/mobile_engine.rs"]
mod tests;

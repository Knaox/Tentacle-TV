//! Ce qu'on demande à Jellyfin quand il ne sert pas le fichier tel quel — UNE
//! règle pour tous les lecteurs, qu'ils fabriquent leur URL ou qu'ils
//! corrigent celle de Jellyfin.
//!
//! Portage à l'identique de `planStream` (`streamPlan.ts`, shared). Ce que
//! fait Jellyfin (mesuré sur 10.11.11, `docs/TRANSCODAGE-MOTEURS.md`) :
//! - la vidéo n'est copiée que si son codec ET sa plage sont déclarés
//!   (`VideoCodec`, `<codec>-rangetype`), et sans plafond de définition ;
//! - un RÉENCODAGE perd toujours le HDR : il ne survit qu'à une COPIE ;
//! - le HEVC n'est encodé que si l'administrateur l'a permis : le déclarer
//!   en tête ne coûte rien.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::audio::{AudioSource, audio_codec_param, audio_conversion_reason, audio_copy_bitrate};
use super::params::Params;
use super::transcode_target::{TranscodeTarget, transcode_target};
use crate::playback::engines::{EngineCapabilities, SegmentContainer, readable_range_types};
use crate::playback::js_number::{js_number_string, js_round, js_truthy, truthy};

/// Le palier : débit TOTAL et définition.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StreamTier {
    pub total_bitrate: f64,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub height: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StreamPlanInput {
    pub engine: EngineCapabilities,
    /// La piste audio lue ; absente : on ne sait pas, le son est converti.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub audio: Option<AudioSource>,
    /// `null` : pas de palier — la vidéo se copie si elle est lisible.
    pub tier: Option<StreamTier>,
    /// Sans palier : la définition que la SORTIE affiche au plus. Seulement
    /// pour une image que le serveur réencode de toute façon : posé sur une
    /// image copiable, il forcerait son réencodage.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub output_max_height: Option<f64>,
}

/// Le transcodage décidé : les paramètres Jellyfin, et ce qu'ils promettent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StreamPlan {
    #[ts(type = "Record<string, string>")]
    pub params: Params,
    /// Le son part tel quel (copie) ; sinon il est converti.
    pub copies_audio: bool,
    /// Pourquoi le son est converti, au sens de Jellyfin (`TranscodeReasons`) ;
    /// `null` : copié, ou piste inconnue.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub audio_reason: Option<crate::wire::FixedStr>,
    /// Le budget du palier, son compris — `null` sans palier.
    pub target: Option<TranscodeTarget>,
}

/// Plafond de sûreté d'une copie : au-delà de tout disque UHD existant.
const COPY_VIDEO_BITRATE: f64 = 139_616_000.0;

/// Débit réservé au son converti d'une copie : AAC 5.1.
const CONVERTED_AUDIO_BITRATE: f64 = 384_000.0;

/// Les codecs vidéo d'un segment : l'AV1 et le VP9 ne voyagent qu'en fMP4.
pub fn segment_video_codecs(engine: &EngineCapabilities) -> Vec<String> {
    engine
        .video_codecs
        .iter()
        .filter(|codec| engine.segment_container == SegmentContainer::Mp4 || *codec == "hevc" || *codec == "h264")
        .cloned()
        .collect()
}

/// `<codec>-rangetype` : sans elle, Jellyfin ne copie jamais une image HDR.
fn set_range_params(params: &mut Params, engine: &EngineCapabilities, codecs: &[String]) {
    let hdr = readable_range_types(engine.hdr).join(",");
    for codec in codecs {
        let ranges = if codec == "h264" { "SDR" } else { hdr.as_str() };
        params.set(format!("{codec}-rangetype"), ranges);
    }
}

pub fn plan_stream(input: &StreamPlanInput) -> StreamPlan {
    let engine = &input.engine;
    let audio = input.audio.as_ref();
    let video_codecs = segment_video_codecs(engine);
    let copy_bitrate = audio_copy_bitrate(engine, audio, input.tier.map(|tier| tier.total_bitrate));
    let copies_audio = copy_bitrate.is_some();
    let audio_reason = if copies_audio {
        None
    } else {
        audio_conversion_reason(engine, audio)
    };
    let mut params = Params::default();
    params.set("VideoCodec", video_codecs.join(","));
    params.set(
        "AudioCodec",
        audio_codec_param(engine, audio.and_then(|audio| audio.codec.as_deref())),
    );
    params.set("AllowAudioStreamCopy", "true");
    params.set("SegmentContainer", engine.segment_container.as_str());
    set_range_params(&mut params, engine, &video_codecs);

    let Some(tier) = input.tier else {
        // Copie de l'image : aucune définition imposée, un plafond de débit
        // au-delà de toute source. Le son copié garde son débit ; converti,
        // de l'AAC 5.1.
        params.set("AllowVideoStreamCopy", "true");
        params.set("VideoBitrate", js_number_string(COPY_VIDEO_BITRATE));
        params.set(
            "AudioBitrate",
            js_number_string(copy_bitrate.unwrap_or(CONVERTED_AUDIO_BITRATE)),
        );
        let channels = if copies_audio { engine.max_audio_channels } else { 6.0 };
        params.set("TranscodingMaxAudioChannels", js_number_string(channels));
        if let Some(height) = input
            .output_max_height
            .filter(|height| js_truthy(*height) && *height > 0.0)
        {
            params.set("MaxWidth", js_number_string(js_round((height * 16.0) / 9.0)));
            params.set("MaxHeight", js_number_string(height));
        }
        return StreamPlan {
            params,
            copies_audio,
            audio_reason,
            target: None,
        };
    };

    // Un palier réencode toujours l'image : son budget est le débit total,
    // moins le son tel qu'il partira — copié à son débit, ou converti au
    // budget du palier.
    let target = transcode_target(tier.total_bitrate, tier.height, copy_bitrate);
    params.set("AllowVideoStreamCopy", "false");
    params.set("EnableAudioVbrEncoding", "true");
    params.set("VideoBitrate", js_number_string(target.video_bitrate));
    params.set("AudioBitrate", js_number_string(target.audio_bitrate));
    let channels = if copies_audio {
        engine.max_audio_channels
    } else {
        target.audio_channels
    };
    params.set("TranscodingMaxAudioChannels", js_number_string(channels));
    params.set("MaxWidth", js_number_string(target.max_width));
    if let Some(height) = truthy(target.max_height) {
        params.set("MaxHeight", js_number_string(height));
    }
    StreamPlan {
        params,
        copies_audio,
        audio_reason,
        target: Some(target),
    }
}

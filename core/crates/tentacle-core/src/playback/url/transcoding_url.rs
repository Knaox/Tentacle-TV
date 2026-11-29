//! Les URL de transcodage que rend JELLYFIN (`TranscodingUrl` de PlaybackInfo :
//! lecteurs web, mobiles et LG), et le palier qu'on y pose. Les URL que
//! fabriquent les lecteurs natifs naissent dans `stream_url` — la même règle
//! (`plan_stream`) décide des deux.
//!
//! Portage à l'identique de `jellyfin/transcodingUrl.ts` (api-client).

use crate::playback::js_number::{js_number_string, truthy};
use crate::playback::plan::{
    AudioSource, ServedAudioParams, StreamTier, TRANSCODE_TIERS, kept_audio_copy_bitrate, transcode_target,
};
use crate::playback::quality::{
    MalformedUri, QualityMediaSource, QualityMediaStream, best_tier_for_budget, digits_param, js_max, text_param,
};

/// Les paramètres qu'un palier impose à une URL de transcodage, quelle que soit leur casse d'origine.
const TARGET_PARAMS: [&str; 5] = [
    "videobitrate",
    "audiobitrate",
    "transcodingmaxaudiochannels",
    "maxwidth",
    "maxheight",
];

/// Ce que l'URL de Jellyfin prévoit pour le son (`kept_audio_copy_bitrate`).
fn served_audio(url: &str) -> Result<ServedAudioParams, MalformedUri> {
    let codecs = text_param(url, "AudioCodec")?.filter(|codecs| !codecs.is_empty());
    let allow_copy = text_param(url, "AllowAudioStreamCopy")?;
    Ok(ServedAudioParams {
        audio_codecs: codecs.map_or_else(Vec::new, |codecs| {
            codecs.to_lowercase().split(',').map(str::to_owned).collect()
        }),
        audio_bitrate: digits_param(url, "AudioBitrate"),
        allow_copy: allow_copy.is_none_or(|allow| allow.to_lowercase() != "false"),
    })
}

/// La piste audio que sert l'URL : son `AudioStreamIndex`, sinon celle par
/// défaut de la source, sinon la première.
fn served_audio_stream<'a>(url: &str, source: Option<&'a QualityMediaSource>) -> Option<&'a QualityMediaStream> {
    let source = source?;
    let audio = || {
        let streams = source.media_streams.as_deref().unwrap_or(&[]);
        streams.iter().filter(|stream| stream.is_kind("Audio"))
    };
    let index = digits_param(url, "AudioStreamIndex").or(source.default_audio_stream_index);
    audio().find(|stream| stream.index == index).or_else(|| audio().next())
}

/// Pose un palier de qualité sur l'URL de transcodage que Jellyfin a rendue.
///
/// Jellyfin y écrit `VideoBitrate = plafond − audio` mais aucune définition :
/// au moment du manifeste il la recalcule d'après ce débit et sert du 720p à
/// 1,2 Mb/s, qui part en blocs à la première scène d'action. On y impose donc
/// le débit, la définition et l'audio du palier — les mêmes que `stream_url`
/// pose sur les URL des lecteurs natifs.
///
/// Le son que Jellyfin a prévu de COPIER (le profil déclare son codec) le
/// reste s'il tient dans le palier : son débit sort alors du budget de
/// l'image, au lieu d'un `AudioBitrate=384000` qui faisait convertir un DTS en
/// AAC. Le reste de l'URL est rendu tel quel, à l'octet près : session,
/// pistes, profils de codecs, plages HDR.
pub fn apply_transcode_target(
    url: &str,
    tier: &StreamTier,
    source: Option<&QualityMediaSource>,
) -> Result<String, MalformedUri> {
    let Some((path, query)) = url.split_once('?') else {
        return Ok(url.to_owned());
    };
    let stream = served_audio_stream(url, source);
    let audio = stream.map(|stream| AudioSource {
        codec: stream.codec.clone(),
        bit_rate: stream.bit_rate,
        channels: stream.channels,
    });
    let copied = kept_audio_copy_bitrate(&served_audio(url)?, audio.as_ref(), tier.total_bitrate);
    let target = transcode_target(tier.total_bitrate, tier.height, copied);
    let mut kept: Vec<String> = query
        .split('&')
        .filter(|pair| {
            let name = pair.split('=').next().unwrap_or("").to_lowercase();
            !pair.is_empty() && !TARGET_PARAMS.contains(&name.as_str())
        })
        .map(str::to_owned)
        .collect();
    // Copié, le son garde ses canaux : c'est la piste d'origine qui part.
    let channels = match copied {
        Some(_) => js_max(
            stream.and_then(|stream| stream.channels).unwrap_or(2.0),
            target.audio_channels,
        ),
        None => target.audio_channels,
    };
    kept.push(format!("VideoBitrate={}", js_number_string(target.video_bitrate)));
    kept.push(format!("AudioBitrate={}", js_number_string(target.audio_bitrate)));
    kept.push(format!("TranscodingMaxAudioChannels={}", js_number_string(channels)));
    kept.push(format!("MaxWidth={}", js_number_string(target.max_width)));
    if let Some(height) = truthy(target.max_height) {
        kept.push(format!("MaxHeight={}", js_number_string(height)));
    }
    Ok(format!("{path}?{}", kept.join("&")))
}

/// Sous ce débit vidéo, Jellyfin quitte le 1080p et choisit seul une définition qu'il affame.
fn starving_below() -> f64 {
    TRANSCODE_TIERS
        .iter()
        .find(|tier| tier.key == "quality1080p")
        .map_or(6_500_000.0, |tier| tier.floor)
}

/// Le transcodage que JELLYFIN a plafonné de lui-même, en « Originale » : la
/// limite de débit du streaming Internet (du serveur ou du compte) s'applique
/// aux lecteurs distants sans qu'aucun palier n'ait été choisi. Jellyfin écrit
/// alors `VideoBitrate = limite − audio` et choisit seul la définition — le
/// 720p à 1,2 Mb/s qui part en blocs dans l'action. Quand le débit permis est
/// sous celui de la source ET sous le plancher du 1080p — la zone où Jellyfin
/// affame l'encodeur —, on y pose le meilleur palier qui tient dans cette
/// limite (`best_tier_for_budget`). Sinon l'URL reste celle de Jellyfin :
/// copie, remux, transcodage de codec à plein débit, ou plafond assez haut
/// pour qu'il garde lui-même le 1080p, voire la 4K d'un téléviseur.
pub fn fit_server_capped_transcode(url: &str, source: Option<&QualityMediaSource>) -> Result<String, MalformedUri> {
    let untouched = || Ok(url.to_owned());
    let video = source.and_then(QualityMediaSource::video);
    let source_video_bitrate = video
        .and_then(|video| video.bit_rate)
        .or(source.and_then(|source| source.bitrate));
    let (Some(video_bitrate), Some(source_video_bitrate)) =
        (truthy(digits_param(url, "VideoBitrate")), truthy(source_video_bitrate))
    else {
        return untouched();
    };
    if video_bitrate >= source_video_bitrate || video_bitrate >= starving_below() {
        return untouched();
    }
    let budget = video_bitrate + digits_param(url, "AudioBitrate").unwrap_or(0.0);
    let Some(tier) = best_tier_for_budget(source, budget) else {
        return untouched();
    };
    match truthy(tier.bitrate) {
        Some(total_bitrate) => apply_transcode_target(
            url,
            &StreamTier {
                total_bitrate,
                height: tier.height,
            },
            source,
        ),
        None => untouched(),
    }
}

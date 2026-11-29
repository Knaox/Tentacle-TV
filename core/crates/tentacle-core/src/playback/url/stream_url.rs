//! Les URL de flux que le CLIENT fabrique : lecture directe, remux
//! progressif, HLS — et celle d'un sous-titre.
//!
//! Portage à l'identique de `buildStreamUrl`, `buildHlsUrl` et
//! `buildSubtitleUrl` (`jellyfin/urlBuilder.ts`, api-client). Ce que le
//! TypeScript lisait du client (adresse de base, jeton, identifiant
//! d'appareil) est une ENTRÉE. Reste à l'appelant : `resolveMediaUrl`, qui
//! réécrit l'URL rendue vers Jellyfin quand la lecture directe est active.
//!
//! Ce que le moteur lit décide de tout (`plan_stream`) : sans palier, l'image
//! est COPIÉE — HDR et Dolby Vision compris, aucune définition imposée — et
//! le son l'est aussi quand le moteur le décode ; avec un palier, débit
//! vidéo, définition et budget audio vont ensemble. La même règle que celle
//! qu'applique `apply_transcode_target` aux URL que rend Jellyfin.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::query::StreamUrlParams;
use crate::playback::engines::{EngineCapabilities, SegmentContainer, safe_fallback_engine};
use crate::playback::js_number::{js_number_string, truthy};
use crate::playback::plan::{AudioSource, StreamPlanInput, StreamTier, plan_stream};

/// Ce que la fabrication lit du client.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StreamUrlContext {
    pub base_url: String,
    pub device_id: String,
    pub access_token: Option<String>,
    /// Cookies httpOnly (web) : aucun `api_key` dans l'URL, le cookie part
    /// seul. Mobile et bureau le mettent : un lecteur natif ne pose pas d'en-tête.
    pub use_credentials: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct StreamUrlOptions {
    pub audio_index: Option<f64>,
    pub media_source_id: Option<String>,
    pub max_bitrate: Option<f64>,
    pub max_height: Option<f64>,
    pub direct_play: Option<bool>,
    pub start_time_ticks: Option<f64>,
    pub play_session_id: Option<String>,
    /// Déprécié, gardé pour le mobile et la TV : jamais lu.
    pub source_video_codec: Option<String>,
    /// Remux progressif (vrai par défaut). Faux pour Safari / iOS (pas de requêtes par plages).
    pub use_progressive_remux: Option<bool>,
    /// Le sous-titre à incruster (PGS, DVDSUB).
    pub subtitle_stream_index: Option<f64>,
    /// Force l'INCRUSTATION (`SubtitleMethod=Encode`) au lieu de la piste HLS
    /// texte : l'ASS/SSA sur AVPlayer, dont la conversion en VTT fait fuiter
    /// les balises. Les sous-titres image sont déjà incrustés d'office.
    pub burn_in_subtitle: Option<bool>,
    /// Pourquoi le serveur transcode (`TranscodeReasons`, noms de l'énumération
    /// de Jellyfin). Sans lui, Jellyfin enregistre `null` et le tableau de bord
    /// ne distingue plus un plafond de débit d'une incompatibilité.
    pub transcode_reasons: Option<Vec<String>>,
    /// Ce que le moteur qui lira sait décoder. Absent : le repli sûr, H.264 + AAC.
    pub engine: Option<EngineCapabilities>,
    /// La piste audio lue, pour la copier si le moteur la lit.
    pub source_audio: Option<AudioSource>,
    /// Sans palier : la définition de la sortie, pour une image que le serveur
    /// réencode de toute façon. Ignorée avec un palier, qui a la sienne.
    pub output_max_height: Option<f64>,
}

/// Les raisons d'une URL de transcodage : celles de l'appelant, sinon celles de la branche.
fn transcode_reasons(options: &StreamUrlOptions, bitrate_cap: bool, audio_reason: Option<&str>) -> Option<String> {
    let mut reasons: Vec<&str> = Vec::new();
    let mut add = |reason| {
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    };
    for reason in options.transcode_reasons.as_deref().unwrap_or(&[]) {
        add(reason.as_str());
    }
    if options.transcode_reasons.as_deref().is_none_or(<[_]>::is_empty) && bitrate_cap {
        add("ContainerBitrateExceedsLimit");
    }
    // Le son converti dit pourquoi (codec, canaux, débit) : c'est la règle qui le sait.
    if let Some(reason) = audio_reason.filter(|reason| !reason.is_empty()) {
        add(reason);
    }
    if options.subtitle_stream_index.is_some_and(|index| index >= 0.0) {
        add("SubtitleCodecNotSupported");
    }
    // `if (reasons)` : une liste qui ne porte qu'une raison vide ne s'écrit pas.
    Some(reasons.join(",")).filter(|joined| !joined.is_empty())
}

pub fn build_stream_url(context: &StreamUrlContext, item_id: &str, options: Option<&StreamUrlOptions>) -> String {
    let fallback = StreamUrlOptions::default();
    let options = options.unwrap_or(&fallback);
    let base_url = &context.base_url;
    let mut params = StreamUrlParams::default();
    if !context.use_credentials {
        params.set("api_key", context.access_token.as_deref().unwrap_or(""));
    }
    if let Some(id) = options.media_source_id.as_deref().filter(|id| !id.is_empty()) {
        params.set("MediaSourceId", id);
    }
    if let Some(index) = options.audio_index {
        params.set("AudioStreamIndex", js_number_string(index));
    }
    if let Some(ticks) = truthy(options.start_time_ticks) {
        params.set("StartTimeTicks", js_number_string(ticks));
    }
    // L'incrustation côté serveur des sous-titres image (PGS, DVDSUB).
    if let Some(index) = options.subtitle_stream_index {
        params.set("SubtitleStreamIndex", js_number_string(index));
        // Explicite (ASS/SSA sur tvOS) : gravé dans la vidéo plutôt que livré
        // en piste HLS texte (`build_hls_url` n'écrasera pas `Encode`).
        if options.burn_in_subtitle == Some(true) {
            params.set("SubtitleMethod", "Encode");
        }
    }

    // Lecture directe : le fichier tel quel, le lecteur choisit codecs et pistes.
    let max_bitrate = truthy(options.max_bitrate);
    if options.direct_play != Some(false) && max_bitrate.is_none() {
        params.set("Static", "true");
        return format!("{base_url}/Videos/{item_id}/stream?{}", params.to_query());
    }

    // Les paramètres communs au transcodage et au remux.
    params.set("DeviceId", context.device_id.as_str());
    if let Some(session) = options.play_session_id.as_deref().filter(|id| !id.is_empty()) {
        params.set("PlaySessionId", session);
    }
    params.set("TranscodingMaxAudioChannels", "6");
    params.set("RequireAvc", "false");
    params.set("context", "Streaming");

    let engine = options.engine.clone().unwrap_or_else(safe_fallback_engine);
    let tier = max_bitrate.map(|total_bitrate| StreamTier {
        total_bitrate,
        height: options.max_height,
    });
    let progressive = tier.is_none() && options.use_progressive_remux != Some(false);
    // Le remux progressif est un MP4 : les règles du fMP4 valent (pas d'AC3 copié).
    let plan = plan_stream(&StreamPlanInput {
        engine: if progressive {
            EngineCapabilities {
                segment_container: SegmentContainer::Mp4,
                ..engine
            }
        } else {
            engine
        },
        audio: options.source_audio.clone(),
        tier,
        output_max_height: if tier.is_some() {
            None
        } else {
            options.output_max_height
        },
    });
    for (key, value) in plan.params.iter() {
        params.set(key, value);
    }
    params.set("CopyTimestamps", "true");
    if let Some(reasons) = transcode_reasons(options, max_bitrate.is_some(), plan.audio_reason) {
        params.set("TranscodeReasons", reasons);
    }

    if progressive {
        params.remove("SegmentContainer");
        return format!("{base_url}/Videos/{item_id}/stream.mp4?{}", params.to_query());
    }
    build_hls_url(base_url, item_id, &mut params)
}

/// Le manifeste HLS d'un titre. ⚠️ Comme le TypeScript, COMPLÈTE `params`
/// (l'objet de l'appelant en ressort modifié).
pub fn build_hls_url(base_url: &str, item_id: &str, params: &mut StreamUrlParams) -> String {
    // Jellyfin 10.10+ refuse StartTimeTicks sur une requête de segment, mais
    // recopie tous les paramètres du manifeste vers les segments : c'est le
    // client qui saute à la position voulue.
    params.remove("StartTimeTicks");
    params.set("BreakOnNonKeyFrames", "true");
    params.set("RequireNonAnamorphic", "false");
    // Incrustation demandée (`Encode` déjà posé) : on ne l'écrase pas.
    if params.get("SubtitleMethod") != Some("Encode") {
        // Les sous-titres TEXTE dans le manifeste : AVPlayer les rend alors
        // nativement et bascule entre eux sans délai. Sans `SubtitleMethod=Hls`,
        // Jellyfin n'émet AUCUNE piste, même avec EnableSubtitlesInManifest.
        params.set("EnableSubtitlesInManifest", "true");
        params.set("SubtitleMethod", "Hls");
    }
    params.set_if_absent("SegmentContainer", "ts");
    params.set("MinSegments", "2");
    format!("{base_url}/Videos/{item_id}/master.m3u8?{}", params.to_query())
}

/// L'URL d'un sous-titre — toujours par le serveur Tentacle : un `<track>`
/// applique CORS, et une piste d'une autre origine est bloquée.
///
/// ⚠️ Tel quel : sans cookies ET sans jeton, le TypeScript écrit
/// `api_key=null` (le gabarit de chaîne), et le jeton n'est pas encodé.
pub fn build_subtitle_url(
    base_url: &str,
    item_id: &str,
    media_source_id: &str,
    stream_index: f64,
    format: &str,
    access_token: Option<&str>,
    use_credentials: bool,
) -> String {
    let index = js_number_string(stream_index);
    let base = format!("{base_url}/Videos/{item_id}/{media_source_id}/Subtitles/{index}/Stream.{format}");
    if use_credentials {
        base
    } else {
        format!("{base}?api_key={}", access_token.unwrap_or("null"))
    }
}

//! L'ouverture d'un lecteur qui FABRIQUE son adresse (l'Apple TV : AVPlayer) :
//! `PlaybackInfo` dit seulement si le fichier se lit tel quel ; sinon l'adresse
//! de conversion est bâtie ici (`build_stream_url` : moteur d'AVPlayer avec les
//! plages HDR de l'écran, raisons de Jellyfin, sous-titre image à graver), puis
//! jugée par les droits du compte. Portage de `resolveServerStream`
//! (`apps/tv/src/utils/tvosServerStream.ts`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::playback::address::{MediaAddressing, is_path_id};
use crate::playback::device::{PlaybackRefusal, PlaybackRights, RightsSource, built_url_refusal};
use crate::playback::engines::{HdrOverride, avplayer_engine, safe_fallback_engine, with_hdr};
use crate::playback::js_number::js_number_string;
use crate::playback::plan::AudioSource;
use crate::playback::profile::{PlaybackProfileRequest, device_profile_json};
use crate::playback::quality::{QualityMediaSource, served_reasons};
use crate::playback::url::StreamUrlOptions;

/// Le débit d'une conversion de secours quand rien ne la borne (`8_000_000`).
const FALLBACK_BITRATE: f64 = 8_000_000.0;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BuiltStreamInput {
    pub item_id: String,
    /// Le profil de l'appareil (celui que l'app construit encore elle-même).
    pub profile: PlaybackProfileRequest,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub media_source_id: Option<String>,
    pub audio_index: f64,
    /// Le sous-titre IMAGE à graver (PGS, VOBSUB, DVB) ; -1 : aucun.
    pub burn_in_index: f64,
    pub force_transcode: bool,
    pub is_transcoding_quality: bool,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_bitrate: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_height: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub rights: Option<PlaybackRights>,
    /// Les plages que l'écran affiche (HDR10, HLG, Dolby Vision).
    #[serde(default)]
    pub hdr: HdrOverride,
}

/// L'adresse fabriquée ; `refusal` : les droits du compte la refusent (elle ne part pas).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BuiltStream {
    pub url: String,
    pub play_session_id: Option<String>,
    pub is_direct_play: bool,
    pub refusal: Option<PlaybackRefusal>,
}

fn truthy(value: Option<f64>) -> Option<f64> {
    value.filter(|value| *value != 0.0 && !value.is_nan())
}

/// `None` : Jellyfin n'a rendu aucune source. Refus : `invalid_item_id`,
/// `no_session`, `unreachable`.
pub async fn open_built_stream(context: &CoreContext, input: BuiltStreamInput) -> Result<Option<BuiltStream>, Refusal> {
    if !is_path_id(&input.item_id) {
        return Err(Refusal("invalid_item_id"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let jellyfin = context.jellyfin()?;
    let cap = truthy(input.max_bitrate).filter(|_| input.is_transcoding_quality);
    let burn_in = (input.burn_in_index >= 0.0).then_some(input.burn_in_index);
    let mut request = JellyfinRequest::post(format!("/Items/{}/PlaybackInfo", input.item_id))
        .query("UserId", session.user.id.as_str())
        .query("StartTimeTicks", "0")
        .query("IsPlayback", "true")
        .query("AutoOpenLiveStream", "true");
    if let Some(cap) = cap {
        request = request.query("MaxStreamingBitrate", js_number_string(cap));
    }
    if let Some(source) = input.media_source_id.as_deref().filter(|source| !source.is_empty()) {
        request = request.query("MediaSourceId", source);
    }
    request = request.query("AudioStreamIndex", js_number_string(input.audio_index));
    if let Some(index) = burn_in {
        request = request.query("SubtitleStreamIndex", js_number_string(index));
    }
    if let Some(height) = truthy(input.max_height).filter(|_| input.is_transcoding_quality) {
        request = request.query("MaxHeight", js_number_string(height));
    }
    let body = json!({ "DeviceProfile": device_profile_json(&input.profile, None) });
    let info: Value = jellyfin
        .fetch(request.json(&body))
        .await
        .map_err(|_| Refusal("unreachable"))?;
    let Some(source) = info.get("MediaSources").and_then(|sources| sources.get(0)).cloned() else {
        return Ok(None);
    };
    let flag = |name: &str| source.get(name).and_then(Value::as_bool).unwrap_or(false);
    let transcoding = source
        .get("TranscodingUrl")
        .and_then(Value::as_str)
        .filter(|url| !url.is_empty());
    let direct_play = flag("SupportsDirectPlay") && transcoding.is_none();
    let quality: Option<QualityMediaSource> = serde_json::from_value(source.clone()).ok();
    let source_audio = source
        .get("MediaStreams")
        .and_then(Value::as_array)
        .and_then(|streams| {
            streams.iter().find(|stream| {
                stream.get("Type").and_then(Value::as_str) == Some("Audio")
                    && stream.get("Index").and_then(Value::as_f64) == Some(input.audio_index)
            })
        })
        .and_then(|stream| serde_json::from_value::<AudioSource>(stream.clone()).ok());
    let play_session_id = (!direct_play).then(|| {
        info.get("PlaySessionId")
            .and_then(Value::as_str)
            .map_or_else(|| context.random.uuid_v4(), str::to_owned)
    });
    let engine = with_hdr(
        &avplayer_engine(),
        HdrOverride {
            hdr10_plus: input.hdr.hdr10,
            dolby_vision_enhancement_layer: None,
            ..input.hdr
        },
    );
    let mut options = StreamUrlOptions {
        media_source_id: input.media_source_id.clone(),
        ..StreamUrlOptions::default()
    };
    if direct_play {
        options.direct_play = Some(true);
    } else {
        options.direct_play = Some(false);
        options.audio_index = Some(input.audio_index);
        options.subtitle_stream_index = burn_in;
        options.burn_in_subtitle = Some(burn_in.is_some());
        options.play_session_id = play_session_id.clone();
        options.source_audio = source_audio;
        if let Some(bitrate) = truthy(input.max_bitrate).filter(|_| input.is_transcoding_quality) {
            options.max_bitrate = Some(bitrate);
            options.max_height = input.max_height;
            options.engine = Some(engine);
        } else {
            let served = served_reasons(quality.as_ref()).unwrap_or_default();
            let reasons = match () {
                _ if input.force_transcode && burn_in.is_some() => vec!["SubtitleCodecNotSupported".to_owned()],
                _ if input.force_transcode || served.is_empty() => vec!["DirectPlayError".to_owned()],
                _ => served,
            };
            let copy_only = input.rights.as_ref().is_some_and(|rights| !rights.video_transcoding);
            options.max_bitrate = (!copy_only).then_some(FALLBACK_BITRATE);
            options.transcode_reasons = Some(reasons);
            options.engine = Some(if input.force_transcode && burn_in.is_none() && !copy_only {
                safe_fallback_engine()
            } else {
                engine
            });
        }
    }
    // L'adresse d'après la route : en direct, la clé du compte en `ApiKey`.
    let url = MediaAddressing::from_access(jellyfin.access().clone()).stream_url(&input.item_id, &options);
    let rights_source: Option<RightsSource> = serde_json::from_value(source).ok();
    let refusal = input
        .rights
        .as_ref()
        .and_then(|rights| built_url_refusal(rights, &url, rights_source.as_ref()));
    Ok(Some(match refusal {
        Some(refusal) => BuiltStream {
            url: String::new(),
            play_session_id: None,
            is_direct_play: false,
            refusal: Some(refusal),
        },
        None => BuiltStream {
            url,
            play_session_id,
            is_direct_play: direct_play,
            refusal: None,
        },
    }))
}

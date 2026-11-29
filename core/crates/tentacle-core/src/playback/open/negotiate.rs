//! La NÉGOCIATION d'une lecture : le profil d'appareil envoyé à Jellyfin
//! (`POST /Items/{id}/PlaybackInfo`, par `context.jellyfin()` — en direct, ou
//! par le relais du serveur), la source choisie, l'adresse du flux fabriquée
//! ici, le refus que méritent les droits du compte, le verdict.
//!
//! Portage de `usePlaybackInfo.fetchPlaybackInfo` et de `directPlayUrl.ts`
//! (l'ancien web, gelé) — sans les deux chemins de l'hôte (fetch direct puis
//! repli) : le routage du moteur les tient (`session/route`).

use serde_json::{Value, json};

use super::native::{actual_start_seconds, native_proxy_path, native_stream_url};
use super::types::{PlaybackOpenFailure, PlaybackOpenInput, PlaybackOpenOutcome, PlaybackOpening, PlaybackTransport};
use super::verdict::{PlaybackVerdictInput, evaluate_playback, is_hdr_source};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinAccess, JellyfinRequest, JellyfinRoute, with_direct_api_key};
use crate::playback::device::{RightsSource, negotiated_refusal, rights_bitrate};
use crate::playback::js_number::js_number_string;
use crate::playback::plan::StreamTier;
use crate::playback::profile::{device_profile_json, profile_ranges};
use crate::playback::quality::QualityMediaSource;
use crate::playback::url::{apply_transcode_target, fit_server_capped_transcode};

const TICKS_PER_SECOND: f64 = 10_000_000.0;

fn failed(failure: PlaybackOpenFailure) -> Result<PlaybackOpenOutcome, Refusal> {
    Ok(PlaybackOpenOutcome::Failed(failure))
}

/// Un identifiant de titre ou de source tel qu'il entre dans un chemin.
fn is_path_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// L'adresse du fichier tel quel (`directPlayUrl`), relance marquée.
fn direct_play_url(access: &JellyfinAccess, item_id: &str, source_id: &str, restart: Option<f64>) -> String {
    let path = format!("/Videos/{item_id}/stream?Static=true&MediaSourceId={source_id}");
    let url = match access.route {
        JellyfinRoute::Direct => with_direct_api_key(
            &format!("{}{path}", access.base_url),
            access.token.as_deref().unwrap_or(""),
        ),
        JellyfinRoute::TentacleProxy => {
            format!(
                "{}{path}&api_key={}",
                access.base_url,
                access.token.as_deref().unwrap_or("")
            )
        }
    };
    match restart.filter(|restart| *restart != 0.0 && !restart.is_nan()) {
        Some(restart) => format!("{url}&tntRestart={}", js_number_string(restart)),
        None => url,
    }
}

/// Les paramètres de `PlaybackInfo`, dans l'ordre d'aujourd'hui.
fn info_request(input: &PlaybackOpenInput, user_id: &str, max_bitrate: Option<f64>) -> JellyfinRequest {
    let number = |value: f64| js_number_string(value);
    let mut request = JellyfinRequest::post(format!("/Items/{}/PlaybackInfo", input.item_id))
        .query("UserId", user_id)
        .query("StartTimeTicks", number(input.start_time_ticks.unwrap_or(0.0)))
        .query("IsPlayback", "true")
        .query("AutoOpenLiveStream", "true");
    if let Some(bitrate) = max_bitrate.filter(|bitrate| *bitrate != 0.0) {
        request = request.query("MaxStreamingBitrate", number(bitrate));
    }
    if let Some(source) = input.media_source_id.as_deref().filter(|source| !source.is_empty()) {
        request = request.query("MediaSourceId", source);
    }
    if let Some(audio) = input.audio_stream_index {
        request = request.query("AudioStreamIndex", number(audio));
    }
    if let Some(subtitle) = input.subtitle_stream_index {
        request = request.query("SubtitleStreamIndex", number(subtitle));
    }
    if let Some(width) = input.max_width.filter(|width| *width != 0.0) {
        request = request.query("MaxWidth", number(width));
    }
    if let Some(height) = input.max_height.filter(|height| *height != 0.0) {
        request = request.query("MaxHeight", number(height));
    }
    request
}

pub async fn open_playback(context: &CoreContext, input: PlaybackOpenInput) -> Result<PlaybackOpenOutcome, Refusal> {
    if !is_path_id(&input.item_id) {
        return Err(Refusal("invalid_item_id"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let rights = input.rights.as_ref();
    if rights.is_some_and(|rights| !rights.media_playback) {
        return failed(PlaybackOpenFailure::Refusal {
            refusal: crate::playback::device::PlaybackRefusal::PlaybackNotAllowed,
        });
    }
    let tier_bitrate = input
        .max_streaming_bitrate
        .and_then(|bitrate| rights_bitrate(Some(bitrate), rights));
    let mut profile = device_profile_json(&input.profile, tier_bitrate);
    if input.force_transcode
        && let Some(object) = profile.as_object_mut()
    {
        object.insert("DirectPlayProfiles".to_owned(), json!([]));
    }
    let requested = tier_bitrate.or_else(|| rights_bitrate(None, rights));
    let jellyfin = context.jellyfin()?;
    let request = info_request(&input, &session.user.id, requested).json(&json!({ "DeviceProfile": profile }));
    let response: Value = match jellyfin.fetch(request).await {
        Ok(body) => body,
        Err(error) => return failed(PlaybackOpenFailure::Request { status: error.status() }),
    };
    let error_code = response.get("ErrorCode").and_then(Value::as_str).map(str::to_owned);
    let Some(source) = response.get("MediaSources").and_then(|sources| sources.get(0)).cloned() else {
        return failed(PlaybackOpenFailure::NoMediaSource {
            jellyfin_error_code: error_code,
        });
    };
    let flag = |name: &str| source.get(name).and_then(Value::as_bool).unwrap_or(false);
    let transcoding_url = source
        .get("TranscodingUrl")
        .and_then(Value::as_str)
        .filter(|url| !url.is_empty());
    let direct_play = flag("SupportsDirectPlay") && transcoding_url.is_none();
    let direct_stream = flag("SupportsDirectStream") && !direct_play;
    let rights_source: Option<RightsSource> = serde_json::from_value(source.clone()).ok();
    let access = jellyfin.access().clone();
    let source_id = source.get("Id").and_then(Value::as_str).map(str::to_owned);

    let url = if direct_play {
        direct_play_url(
            &access,
            &input.item_id,
            source_id.as_deref().unwrap_or(""),
            input.restart,
        )
    } else if let Some(transcoding_url) = transcoding_url {
        let quality_source: Option<QualityMediaSource> = serde_json::from_value(source.clone()).ok();
        let path = match tier_bitrate {
            Some(total_bitrate) => apply_transcode_target(
                transcoding_url,
                &StreamTier {
                    total_bitrate,
                    height: input.max_height,
                },
                quality_source.as_ref(),
            ),
            None => fit_server_capped_transcode(transcoding_url, quality_source.as_ref()),
        }
        .map_err(|_| Refusal("malformed_transcoding_url"))?;
        if let Some(refusal) = rights_source
            .as_ref()
            .and_then(|source| negotiated_refusal(rights, source, false, Some(&path)))
        {
            return failed(PlaybackOpenFailure::Refusal { refusal });
        }
        let native = input.native.clone().unwrap_or_default();
        let url = match access.route {
            JellyfinRoute::Direct => with_direct_api_key(
                &format!("{}{path}", access.base_url),
                access.token.as_deref().unwrap_or(""),
            ),
            JellyfinRoute::TentacleProxy => format!(
                "{}{}",
                access.base_url,
                native_proxy_path(&path, &native, access.token.as_deref())
            ),
        };
        native_stream_url(&url, &native)
    } else {
        if let Some(refusal) = rights_source
            .as_ref()
            .and_then(|source| negotiated_refusal(rights, source, false, None))
        {
            return failed(PlaybackOpenFailure::Refusal { refusal });
        }
        return failed(PlaybackOpenFailure::NoMediaSource {
            jellyfin_error_code: Some(error_code.unwrap_or_else(|| "NoCompatibleStream".to_owned())),
        });
    };

    let offset_ticks = input.start_time_ticks.unwrap_or(0.0);
    let stream_offset = if !direct_play && offset_ticks > 0.0 {
        offset_ticks / TICKS_PER_SECOND
    } else {
        0.0
    };
    let video = source
        .get("MediaStreams")
        .and_then(Value::as_array)
        .and_then(|streams| {
            streams
                .iter()
                .find(|stream| stream.get("Type").and_then(Value::as_str) == Some("Video"))
        });
    let verdict = evaluate_playback(&PlaybackVerdictInput {
        supports_direct_play: flag("SupportsDirectPlay"),
        supports_direct_stream: flag("SupportsDirectStream"),
        transcoding_url: transcoding_url.map(str::to_owned),
        transcode_reasons: source.get("TranscodeReasons").cloned(),
        source_video_codec: video
            .and_then(|video| video.get("Codec"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        source_hdr: Some(is_hdr_source(video)),
        client_accepts_hdr: Some(profile_ranges(&profile).len() > 2),
    });
    let transcode_start_seconds = transcoding_url
        .filter(|_| !direct_play)
        .map_or(0.0, actual_start_seconds);
    let transport = match access.route {
        JellyfinRoute::Direct => PlaybackTransport::Direct,
        JellyfinRoute::TentacleProxy => PlaybackTransport::Proxy,
    };
    Ok(PlaybackOpenOutcome::Opened(Box::new(PlaybackOpening {
        stream_url: url,
        play_session_id: response.get("PlaySessionId").and_then(Value::as_str).map(str::to_owned),
        media_source_id: source_id,
        media_source: source,
        is_direct_play: direct_play,
        is_direct_stream: direct_stream,
        stream_offset,
        transcode_start_seconds,
        verdict,
        requested_bps: requested.or_else(|| profile.get("MaxStreamingBitrate").and_then(Value::as_f64)),
        transport,
    })))
}

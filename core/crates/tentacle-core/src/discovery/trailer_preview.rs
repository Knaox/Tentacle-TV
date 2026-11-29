//! Le FLUX de l'aperçu au survol d'une carte (`GET /api/trailers/preview`,
//! capacité `trailers.preview`) : le serveur choisit la bande-annonce, la
//! vérifie et la RELAIE (`/api/trailers/hls/…`, `/api/trailers/file/…`, jeton
//! dans l'adresse). Portage de `trailerPreviewPath`, `isTrailerPreview`
//! (`packages/shared/src/trailers/trailerPreview.ts`) et des délais de
//! `trailerPreviewStream.ts` (api-client) : ce que la carte en fait — trouvé,
//! rien à montrer, ou redemander plus tard — est décidé ICI.
//!
//! En connexion DIRECTE (aucun serveur Tentacle) : `trailer_preview_direct` —
//! la première entrée du catalogue que le cœur tire de Jellyfin.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::TRAILER_PREVIEW;
use super::preview::timing::TRAILER_PREVIEW_TIMING;
use super::trailer_stream::{RelayHeader, RelayStream};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::{Provider, TentacleError};

const HLS_MIME: &str = "application/vnd.apple.mpegurl";
const MP4_MIME: &str = "video/mp4";
/// `TRAILER_PREVIEW_NO_TRAILER_TTL_MS`, `TRAILER_PREVIEW_UNAVAILABLE_TTL_MS`.
const NO_TRAILER_TTL_MS: f64 = 3_600_000.0;
const UNAVAILABLE_TTL_MS: f64 = 600_000.0;
/// Le jeton du relais expire : une minute de marge pour une lecture qui démarre.
const EXPIRY_MARGIN_MS: f64 = 60_000.0;

/// Pourquoi il n'y a rien à montrer (les refus du serveur, et les nôtres).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewMissReason")]
pub enum PreviewMissReason {
    NoTrailer,
    Unavailable,
    RateLimited,
    /// Panne, réponse illisible : passager.
    Failed,
    /// La fonction n'existe pas ici (serveur d'avant, hors ligne).
    Unsupported,
}

/// Ce que la carte fait de la demande. `Missing` avec `retryInMs` : refus
/// passager, la machine redemande à l'échéance (`streamRetry`) si le survol
/// tient ; sans : `streamMissing`. `ttlMs` : combien de temps la réponse vaut
/// (la carte la garde autant, sans redemander).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPreviewOutcome")]
pub enum TrailerPreviewOutcome {
    Found {
        stream: RelayStream,
        headers: Vec<RelayHeader>,
        /// Les hauteurs des niveaux du flux HLS (`heights` du serveur) : le départ se choisit
        /// d'après la mini-carte (`previewStart`). Vide : un MP4, une bande-annonce locale.
        heights: Vec<f64>,
        /// Une VOSTFR : ses sous-titres sont incrustés dans la bande du bas (jamais rognée).
        burned_subtitles: bool,
        ttl_ms: f64,
    },
    Missing {
        reason: PreviewMissReason,
        #[ts(optional = nullable)]
        retry_in_ms: Option<f64>,
        ttl_ms: f64,
    },
}

/// L'identifiant Jellyfin d'un titre, sous sa forme courte (`previewItemIdOf`).
pub fn preview_item_id_of(value: &str) -> Option<String> {
    let hex = |text: &str| text.bytes().all(|byte| byte.is_ascii_hexdigit());
    let dashed = value.len() == 36 && value.split('-').map(str::len).eq([8, 4, 4, 4, 12]) && value.split('-').all(hex);
    (value.len() == 32 && hex(value) || dashed).then(|| value.replace('-', "").to_ascii_lowercase())
}

/// La langue principale, en minuscules (`fr-CA` → `fr`) ; `None` illisible (`previewLangOf`).
pub fn preview_lang_of(value: &str) -> Option<String> {
    let mut parts = value.split(['-', '_']);
    let primary = parts.next()?;
    let primary_ok = (2..=3).contains(&primary.len()) && primary.bytes().all(|byte| byte.is_ascii_alphabetic());
    let rest_ok =
        parts.all(|part| (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    (primary_ok && rest_ok).then(|| primary.to_ascii_lowercase())
}

/// `trailerPreviewPath` pour un titre de la bibliothèque ; `None` : rien à demander. Toujours
/// `dm=1`, comme la référence (`trailerPreviewStream.ts`) : mpv lit aussi un aperçu Dailymotion
/// (AlloCiné) relayé — sans lui, le serveur ne propose que YouTube.
pub fn preview_path(item_id: &str, lang: Option<&str>) -> Option<String> {
    let item_id = preview_item_id_of(item_id)?;
    let mut path = format!("/api/trailers/preview?itemId={item_id}");
    if let Some(lang) = lang.and_then(preview_lang_of) {
        path.push_str(&format!("&lang={lang}"));
    }
    path.push_str("&dm=1");
    Some(path)
}

fn is_yt_id(text: &str) -> bool {
    text.len() == 11
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn is_dm_id(text: &str) -> bool {
    (5..=12).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Une réponse 200 lue défensivement (`isTrailerPreview`).
#[derive(Clone, Debug, PartialEq)]
pub struct ReadPreview {
    pub stream: RelayStream,
    /// Une VOSTFR (sous-titres incrustés).
    pub burned: bool,
    pub expires_at: f64,
    /// Les hauteurs des niveaux (les nombres lisibles de `heights`).
    pub heights: Vec<f64>,
}

/// Une réponse 200 lue défensivement (`isTrailerPreview`) : le flux, l'incrustation, l'échéance.
pub fn read_preview(body: &Value, server_url: &str) -> Option<ReadPreview> {
    let yt_id = body.get("ytId")?.as_str()?;
    let source = body.get("source");
    let dailymotion = yt_id.is_empty()
        && source.and_then(|s| s.get("kind")).and_then(Value::as_str) == Some("dailymotion")
        && source
            .and_then(|s| s.get("videoId"))
            .and_then(Value::as_str)
            .is_some_and(is_dm_id);
    let path = body.get("path")?.as_str()?;
    let mime = body.get("mimeType")?.as_str()?;
    let expires_at = body.get("expiresAt")?.as_f64().filter(|at| at.is_finite())?;
    let lists = body.get("heights").is_some_and(Value::is_array) && body.get("qualities").is_some_and(Value::is_array);
    let valid = (is_yt_id(yt_id) || dailymotion)
        && path.starts_with("/api/trailers/")
        && (mime == HLS_MIME || mime == MP4_MIME)
        && lists;
    valid.then(|| {
        let stream = RelayStream {
            url: format!("{}{path}", server_url.trim_end_matches('/')),
            hls: mime == HLS_MIME,
        };
        let burned = body.get("version").and_then(Value::as_str) == Some("subtitled");
        let heights = body
            .get("heights")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_f64).filter(|h| *h > 0.0).collect())
            .unwrap_or_default();
        ReadPreview {
            stream,
            burned,
            expires_at,
            heights,
        }
    })
}

/// Le délai avant de redemander après un refus passager (`previewRetryDelayMs`) ;
/// `None` : le refus n'est pas passager.
pub fn retry_in_ms(reason: PreviewMissReason, retries: f64) -> Option<f64> {
    let timing = TRAILER_PREVIEW_TIMING;
    match reason {
        PreviewMissReason::RateLimited => {
            Some((timing.rate_limit_default_ms * 2f64.powf(retries.max(0.0))).min(timing.rate_limit_max_ms))
        }
        PreviewMissReason::Failed => Some(timing.transient_failure_ms),
        _ => None,
    }
}

/// Combien de temps un refus vaut (`trailerPreviewResultTtl`).
pub fn missing_ttl_ms(reason: PreviewMissReason) -> f64 {
    match reason {
        PreviewMissReason::NoTrailer | PreviewMissReason::Unsupported => NO_TRAILER_TTL_MS,
        PreviewMissReason::Unavailable => UNAVAILABLE_TTL_MS,
        PreviewMissReason::RateLimited => TRAILER_PREVIEW_TIMING.rate_limit_default_ms,
        PreviewMissReason::Failed => TRAILER_PREVIEW_TIMING.transient_failure_ms,
    }
}

pub fn missing(reason: PreviewMissReason, retries: f64) -> TrailerPreviewOutcome {
    TrailerPreviewOutcome::Missing {
        reason,
        retry_in_ms: retry_in_ms(reason, retries),
        ttl_ms: missing_ttl_ms(reason),
    }
}

/// Un statut d'erreur du serveur → la raison (404 : on ne distingue pas `no_trailer`
/// d'`unavailable` sans le corps — la plus prudente, `unavailable`, retient dix minutes).
pub fn reason_of_error(error: &TentacleError) -> PreviewMissReason {
    match error {
        TentacleError::Status(429) => PreviewMissReason::RateLimited,
        TentacleError::Status(400) => PreviewMissReason::NoTrailer,
        TentacleError::NotFound => PreviewMissReason::Unavailable,
        _ => PreviewMissReason::Failed,
    }
}

fn bearer(token: Option<&String>) -> Vec<RelayHeader> {
    token
        .map(|token| RelayHeader {
            name: "Authorization".to_owned(),
            value: format!("Bearer {token}"),
        })
        .into_iter()
        .collect()
}

/// Le serveur Tentacle : son aperçu vérifié et relayé.
pub(super) async fn from_server(
    context: &CoreContext,
    path: &str,
    retries: f64,
) -> Result<TrailerPreviewOutcome, Refusal> {
    let server = context.tentacle()?;
    let body = match server.get::<Value>(path).await {
        Ok(body) => body,
        Err(error) => return Ok(missing(reason_of_error(&error), retries)),
    };
    let access = server.access();
    let Some(read) = read_preview(&body, &access.server_url) else {
        return Ok(missing(PreviewMissReason::Failed, retries));
    };
    Ok(found(read, access.token.as_ref(), context))
}

/// Une réponse lue → ce que la carte en fait (aussi pour la préparation, `trailer_preview_warm`).
pub fn found(read: ReadPreview, token: Option<&String>, context: &CoreContext) -> TrailerPreviewOutcome {
    let ReadPreview {
        stream,
        burned,
        expires_at,
        heights,
    } = read;
    // Le web servi par le serveur lui-même : chemin relatif, la page le résout.
    let ttl = (expires_at - EXPIRY_MARGIN_MS - context.now_ms() as f64)
        .clamp(0.0, TRAILER_PREVIEW_TIMING.stream_cache_max_ms);
    TrailerPreviewOutcome::Found {
        stream,
        headers: bearer(token),
        heights,
        burned_subtitles: burned,
        ttl_ms: ttl,
    }
}

/// L'aperçu d'un titre de la bibliothèque. `retries` : les refus passagers déjà
/// essuyés pendant ce survol (`state.retries` de la machine).
pub async fn trailer_preview(
    context: &CoreContext,
    item_id: &str,
    lang: Option<&str>,
    retries: f64,
) -> Result<TrailerPreviewOutcome, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let Some(path) = preview_path(item_id, lang) else {
        return Err(Refusal("invalid_item_id"));
    };
    match context.capabilities.provider_of(&TRAILER_PREVIEW, context) {
        Some(Provider::Tentacle) => from_server(context, &path, retries).await,
        Some(Provider::Jellyfin) => {
            let id = preview_item_id_of(item_id).unwrap_or_default();
            super::trailer_preview_direct::from_library(context, &id, lang, retries).await
        }
        _ => Ok(missing(PreviewMissReason::Unsupported, retries)),
    }
}

//! Le CHARGEMENT des passages d'un titre, réseau compris — dans les deux modes.
//!
//! - Avec un serveur Tentacle : SON résolveur (`GET /api/playback/segments/:id`),
//!   relu avec tolérance — ce que fait `usePlaybackSegments` (api-client). Tout
//!   ce qui n'est pas le contrat (serveur d'avant, réseau, réponse étrangère)
//!   vaut « rien », jamais une erreur : un lecteur privé de passages lit quand même.
//! - En direct : le cœur interroge Jellyfin lui-même, avec le jeton du compte,
//!   et résout ici. Les sources et leur ordre sont ceux du serveur
//!   (`apps/backend/src/services/jellyfinSegments.ts`) : le titre (durée,
//!   chapitres), l'API Media Segments et les ancêtres ENSEMBLE ; puis, pour un
//!   épisode que l'API native ne connaît pas, le greffon intro-skipper — son
//!   dictionnaire, sinon ses propriétés nommées. Une source muette (404,
//!   réseau, forme étrangère) vaut `null` et ne casse pas les autres. Prouvé
//!   contre le service du serveur : `core/parity/playback/segments.load.cases.json`.
//!
//! ⚠️ En direct, il n'y a pas d'analyse de fin de média : elle lit les
//! vignettes côté serveur. Les génériques y sont ceux des fournisseurs et des
//! chapitres, sans les scènes qu'elle seule trouve. Ni cache : le client garde
//! la réponse (une demande par titre et par lecture).

use serde_json::Value;

use super::load_sources::{
    chapter_markers, collection_folder_id, dict_usable, has_native_segments, is_episode, media_segments, plugin_dict,
    plugin_timestamps, runtime_ms,
};
use super::resolve::{SegmentSources, resolve_playback_segments};
use super::types::{PlaybackSegmentsResponse, parse_playback_segments_response};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::library::remote::fetch::join_all;
use crate::offline::rules::js_date::js_date_to_iso_string;
use crate::session::SessionMode;

/// Au-delà, une source est tenue pour muette (le délai du serveur).
const SOURCE_TIMEOUT_MS: u64 = 8_000;
const ITEM_ID_MAX_LENGTH: usize = 64;

/// Un identifiant de titre tel que le serveur l'accepte (`^[A-Za-z0-9-]+$`,
/// 64 caractères au plus) : il entre dans un chemin, rien d'autre n'y passe.
pub fn is_segment_item_id(item_id: &str) -> bool {
    !item_id.is_empty()
        && item_id.len() <= ITEM_ID_MAX_LENGTH
        && item_id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Les passages d'un titre. `None` : le serveur Tentacle n'a pas rendu le
/// contrat (en direct, le cœur en rend toujours un, vide au pire).
pub async fn load_playback_segments(
    context: &CoreContext,
    item_id: &str,
) -> Result<Option<PlaybackSegmentsResponse>, Refusal> {
    if !is_segment_item_id(item_id) {
        return Err(Refusal("invalid_item_id"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    // Hors ligne : les passages GARDÉS avec le titre (`meta/<id>/segments.json`, sinon ses chapitres) —
    // « passer l'intro / le générique » marche sans serveur (contrat du hors ligne, vague 4I).
    if crate::connectivity::offline_now(context) {
        return Ok(crate::offline::local_server::open(context).map(|local| local.segments(item_id)));
    }
    Ok(match session.mode {
        SessionMode::Server => from_server(context, item_id).await,
        SessionMode::Direct => Some(from_jellyfin(context, &context.jellyfin()?, &session.user.id, item_id).await),
    })
}

async fn from_server(context: &CoreContext, item_id: &str) -> Option<PlaybackSegmentsResponse> {
    let server = context.tentacle().ok()?;
    let raw: Value = server.get(&format!("/api/playback/segments/{item_id}")).await.ok()?;
    parse_playback_segments_response(&raw)
}

/// Une source de Jellyfin : `None` pour tout ce qui n'est pas un 200 lisible —
/// le réseau comme le 404, et un corps qui ne dit rien (`null`).
async fn read(context: &CoreContext, jellyfin: &JellyfinClient, request: JellyfinRequest) -> Option<Value> {
    let response = context
        .timers
        .timeout(SOURCE_TIMEOUT_MS, jellyfin.send(request))
        .await
        .ok()?
        .ok()?;
    response.json().filter(|body: &Value| !body.is_null())
}

async fn from_jellyfin(
    context: &CoreContext,
    jellyfin: &JellyfinClient,
    user_id: &str,
    item_id: &str,
) -> PlaybackSegmentsResponse {
    // ⚠️ `GET /Items/{id}` exige un `userId` : sans lui, Jellyfin 10.11 répond
    // 400, et la durée comme les chapitres seraient perdus pour tous les titres.
    let item_request = JellyfinRequest::get(format!("/Items/{item_id}"))
        .query("userId", user_id)
        .query("fields", "Chapters");
    let native_request = JellyfinRequest::get(format!("/MediaSegments/{item_id}"));
    let ancestors_request = JellyfinRequest::get(format!("/Items/{item_id}/Ancestors")).query("userId", user_id);
    let mut answers = join_all(vec![
        Box::pin(read(context, jellyfin, item_request)),
        Box::pin(read(context, jellyfin, native_request)),
        Box::pin(read(context, jellyfin, ancestors_request)),
    ])
    .await
    .into_iter();
    let (item, native, ancestors) = (
        answers.next().flatten(),
        answers.next().flatten(),
        answers.next().flatten(),
    );
    // Jellyfin muet sur le titre ET sur ses passages : le serveur sert alors
    // du vide — ce que les ancêtres diraient seuls n'est pas gardé.
    let ancestors = ancestors.filter(|_| item.is_some() || native.is_some());

    // Les routes du greffon n'existent que pour les épisodes, et ne sont
    // interrogées que si l'API native n'a rien dit (la priorité, elle,
    // appartient au résolveur).
    let (mut dict, mut timestamps) = (None, None);
    if !has_native_segments(native.as_ref()) && is_episode(item.as_ref()) {
        let dict_request = JellyfinRequest::get(format!("/Episode/{item_id}/IntroSkipperSegments"));
        dict = plugin_dict(read(context, jellyfin, dict_request).await.as_ref());
        if !dict.as_ref().is_some_and(dict_usable) {
            let timestamps_request = JellyfinRequest::get(format!("/Episode/{item_id}/Timestamps"));
            timestamps = plugin_timestamps(read(context, jellyfin, timestamps_request).await.as_ref());
        }
    }

    let sources = SegmentSources {
        media_segments: media_segments(native.as_ref()),
        plugin_dict: dict,
        plugin_timestamps: timestamps,
        chapters: chapter_markers(item.as_ref()),
        tail: None,
    };
    // `new Date().toISOString()` — l'heure de l'hôte, jamais celle du système.
    let resolved_at = js_date_to_iso_string(context.now_ms() as f64).unwrap_or_default();
    resolve_playback_segments(
        item_id,
        runtime_ms(item.as_ref()),
        &sources,
        &resolved_at,
        collection_folder_id(ancestors.as_ref()).as_deref(),
    )
}

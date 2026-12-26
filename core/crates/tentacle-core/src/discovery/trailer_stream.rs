//! Le flux RELAYÉ d'une bande-annonce en ligne (`GET /api/trailers/resolve`,
//! capacité `trailers.player`) : le serveur extrait la vidéo (YouTube,
//! Dailymotion) et la RELAIE — jamais une adresse du fournisseur rendue au
//! client. Portage de `trailerResolveQuery` (`trailers/player/trailerQueue.ts`)
//! et, pour l'adresse et la sorte du flux, de `parseTrailerResolve`
//! (`trailers/player/trailerStream.ts`). Les qualités et les sous-titres du
//! lecteur complet ne sont pas lus ici (pas d'écran pour eux encore).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::TRAILER_RELAY;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::{Provider, TentacleError};

const HLS_MIME: &str = "application/vnd.apple.mpegurl";
/// Une base de lecture pour un serveur sans adresse connue (jamais jointe).
const SAME_ORIGIN: &str = "http://same-origin.invalid";

/// Une vidéo en ligne du catalogue, lue par le relais.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DiscoveryRelayedPlayback")]
pub enum RelayedPlayback {
    Youtube { yt_id: String },
    Dailymotion { video_id: String },
}

/// Le flux à ouvrir : son adresse (derrière le serveur), sa sorte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryRelayStream")]
pub struct RelayStream {
    pub url: String,
    /// Un maître HLS (sinon un fichier progressif).
    pub hls: bool,
}

/// Un en-tête à joindre aux requêtes du flux (le bureau : le jeton du compte ;
/// le web n'en a pas, son cookie suffit). Jamais journalisé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryRelayHeader")]
pub struct RelayHeader {
    pub name: String,
    pub value: String,
}

/// Ce que le serveur répond d'une demande de flux. Un refus n'est pas une
/// panne : c'est une RÉPONSE que l'écran traduit en geste.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerStreamResult")]
pub enum TrailerStreamResult {
    Ready {
        stream: RelayStream,
        headers: Vec<RelayHeader>,
    },
    /// Le serveur ne peut pas extraire la vidéo maintenant : le lecteur officiel.
    Embed,
    /// Aucun flux lisible pour cette vidéo, ou la fonction n'existe pas ici.
    Unavailable,
    /// Panne, réponse illisible.
    Failed,
}

fn word_or_dash(text: &str) -> bool {
    text.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// Les paramètres de `/resolve` : `ytId=…` ou `dmId=…` (`trailerResolveQuery`).
/// Un identifiant du catalogue n'a rien à encoder ; tout autre est refusé
/// avant de partir dans une adresse (`None`).
pub fn resolve_query(playback: &RelayedPlayback) -> Option<String> {
    match playback {
        RelayedPlayback::Youtube { yt_id } if yt_id.len() == 11 && word_or_dash(yt_id) => Some(format!("ytId={yt_id}")),
        RelayedPlayback::Dailymotion { video_id }
            if (5..=12).contains(&video_id.len()) && video_id.bytes().all(|byte| byte.is_ascii_alphanumeric()) =>
        {
            Some(format!("dmId={video_id}"))
        }
        _ => None,
    }
}

/// La réponse de `resolve` → le flux ; `None` sans flux lisible
/// (`parseTrailerResolve`, pour `url` et `type`). Le chemin relayé se pose
/// derrière l'adresse du serveur ; à défaut, l'adresse d'un serveur d'avant.
pub fn read_stream(body: &Value, server_url: &str) -> Option<RelayStream> {
    let body = body.as_object()?;
    let url = match body.get("path").and_then(Value::as_str) {
        Some(path) if path.starts_with('/') => format!("{server_url}{path}"),
        _ => body.get("url").and_then(Value::as_str)?.to_owned(),
    };
    url.starts_with("http").then(|| RelayStream {
        url,
        hls: body.get("mimeType").and_then(Value::as_str) == Some(HLS_MIME),
    })
}

/// Le flux d'une vidéo en ligne : relayé par le serveur ; en connexion directe, résolu par
/// l'appareil (`trailer_stream_direct`). Sans la fonction (serveur d'avant) : indisponible,
/// sans requête.
pub async fn trailer_stream(context: &CoreContext, playback: &RelayedPlayback) -> Result<TrailerStreamResult, Refusal> {
    Ok(trailer_stream_with_body(context, playback).await?.0)
}

/// La même, avec la réponse du serveur : la séance (`trailer_show`) y lit aussi les sous-titres et la piste jouée.
pub(super) async fn trailer_stream_with_body(
    context: &CoreContext,
    playback: &RelayedPlayback,
) -> Result<(TrailerStreamResult, Option<Value>), Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    match context.capabilities.provider_of(&TRAILER_RELAY, context) {
        Some(Provider::Tentacle) => {}
        // Connexion directe : l'appareil résout la vidéo lui-même.
        Some(Provider::Jellyfin) => {
            return Ok((
                super::trailer_stream_direct::direct_stream(context, playback).await?,
                None,
            ));
        }
        _ => return Ok((TrailerStreamResult::Unavailable, None)),
    }
    let query = resolve_query(playback).ok_or(Refusal("invalid_item_id"))?;
    let server = context.tentacle()?;
    let body = match server.get::<Value>(&format!("/api/trailers/resolve?{query}")).await {
        Ok(body) => body,
        // 409 : le serveur demande le lecteur officiel pour cette vidéo (`fallback: "embed"`).
        Err(TentacleError::Status(409)) => return Ok((TrailerStreamResult::Embed, None)),
        Err(TentacleError::NotFound) => return Ok((TrailerStreamResult::Unavailable, None)),
        Err(_) => return Ok((TrailerStreamResult::Failed, None)),
    };
    let access = server.access();
    // Le web servi par le serveur lui-même peut ne pas connaître d'adresse (même
    // origine) : le chemin relayé reste alors relatif, la page le résout.
    let base = if access.server_url.is_empty() {
        SAME_ORIGIN
    } else {
        access.server_url.as_str()
    };
    let stream = read_stream(&body, base).map(|mut stream| {
        if let Some(path) = stream.url.strip_prefix(SAME_ORIGIN) {
            stream.url = path.to_owned();
        }
        stream
    });
    let result = match stream {
        Some(stream) => TrailerStreamResult::Ready {
            stream,
            headers: access
                .token
                .iter()
                .map(|token| RelayHeader {
                    name: "Authorization".to_owned(),
                    value: format!("Bearer {token}"),
                })
                .collect(),
        },
        None => TrailerStreamResult::Unavailable,
    };
    Ok((result, Some(body)))
}

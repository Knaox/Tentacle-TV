//! Le flux d'une bande-annonce YouTube en connexion DIRECTE : pas de relais —
//! l'appareil résout la vidéo lui-même (`youtube`) et la donne à son lecteur,
//! le maître réécrit DANS l'adresse (`trailer_master_render`) : H.264 seul, UNE
//! piste audio (un doublage humain dans la langue de l'interface, sinon
//! l'originale — jamais un doublage par IA), les adresses de YouTube telles
//! quelles.
//!
//! Ce qui ne se lit pas ainsi rend la réponse que le serveur rendrait : `embed`
//! (YouTube bride l'adresse, budget épuisé — l'écran propose le lecteur
//! officiel, sur le bureau « Ouvrir sur YouTube »), `unavailable` (vidéo
//! retirée, soumise à un âge, sans flux lisible), `failed` (passager).

use super::trailer_master_render::{heights_of, inline_url, render_master};
use super::trailer_stream::{RelayHeader, RelayStream, RelayedPlayback, TrailerStreamResult, resolve_query};
use super::youtube::guard::Purpose;
use super::youtube::{Resolution, Resolved, resolve};
use crate::context::CoreContext;
use crate::door::Refusal;

/// L'en-tête à joindre aux requêtes du flux : le `User-Agent` de l'extraction.
pub fn stream_headers(resolved: &Resolved) -> Vec<RelayHeader> {
    vec![RelayHeader {
        name: "User-Agent".to_owned(),
        value: resolved.user_agent.to_owned(),
    }]
}

/// Le flux à donner au lecteur : le maître dans l'adresse ; `height` : réduit à cette qualité.
pub fn stream_of(resolved: &Resolved, height: Option<f64>) -> RelayStream {
    RelayStream {
        url: inline_url(&render_master(&resolved.master, height)),
        hls: true,
    }
}

/// Le flux d'une vidéo en ligne, résolue par l'appareil. Dailymotion (AlloCiné) n'existe
/// qu'avec un serveur.
pub async fn direct_stream(context: &CoreContext, playback: &RelayedPlayback) -> Result<TrailerStreamResult, Refusal> {
    // L'identifiant part dans une requête : il se lit avant tout.
    resolve_query(playback).ok_or(Refusal("invalid_item_id"))?;
    let RelayedPlayback::Youtube { yt_id } = playback else {
        return Ok(TrailerStreamResult::Unavailable);
    };
    let lang = context.net.language();
    Ok(
        match resolve(context, yt_id, lang.as_deref(), Purpose::Playback).await {
            Resolution::Ready(resolved) => {
                // La visionneuse : la plus haute qualité gardée, seule (le lecteur n'en change pas).
                let top = heights_of(&resolved.master).first().copied();
                TrailerStreamResult::Ready {
                    stream: stream_of(&resolved, top),
                    headers: stream_headers(&resolved),
                }
            }
            Resolution::Blocked | Resolution::Budget { .. } => TrailerStreamResult::Embed,
            Resolution::Gone | Resolution::NoStream => TrailerStreamResult::Unavailable,
            Resolution::Failed => TrailerStreamResult::Failed,
        },
    )
}

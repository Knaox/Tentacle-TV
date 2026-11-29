//! L'APERÇU au survol en connexion DIRECTE (aucun serveur Tentacle) : la
//! bande-annonce que le bouton de la fiche lancerait — la première entrée du
//! catalogue que le cœur tire de Jellyfin (`trailer_library_catalog`) qui se
//! laisse lire. Une bande-annonce LOCALE est un fichier de la bibliothèque :
//! son flux progressif, chez Jellyfin, avec le jeton du compte. Une vidéo
//! YouTube est résolue par l'appareil (`youtube`), sous son garde-fou.
//!
//! Les essais suivent la règle du serveur (`previewCandidates.ts`,
//! `attemptsOf`) : trois au plus par portée, cinq en tout.

use std::collections::HashMap;

use super::preview::timing::TRAILER_PREVIEW_TIMING;
use super::trailer_catalog::{TrailerEntry, TrailerPlayback, TrailerScope};
use super::trailer_library_catalog::catalog_from_library;
use super::trailer_master_render::heights_of;
use super::trailer_preview::{PreviewMissReason, TrailerPreviewOutcome, missing};
use super::trailer_rank::played_trailer_version;
use super::trailer_stream::RelayStream;
use super::trailer_stream_direct::{stream_headers, stream_of};
use super::youtube::guard::Purpose;
use super::youtube::{Resolution, Resolved, resolve};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::with_direct_api_key;

/// Les adresses de YouTube expirent : une minute de marge pour une lecture qui démarre.
const EXPIRY_MARGIN_MS: i64 = 60_000;
/// `MAX_ATTEMPTS_PER_SCOPE`, `MAX_ATTEMPTS`.
const MAX_ATTEMPTS_PER_SCOPE: usize = 3;
const MAX_ATTEMPTS: usize = 5;

fn scope_key(scope: &TrailerScope) -> String {
    match scope {
        TrailerScope::Movie => "movie".to_owned(),
        TrailerScope::Series => "series".to_owned(),
        TrailerScope::Season { season } => format!("s{season}"),
    }
}

/// Les entrées à ESSAYER, dans l'ordre du catalogue (`attemptsOf`) : si celles
/// de la saison ne se lisent pas, les autres portées ont leur tour.
pub fn attempts_of(entries: &[TrailerEntry]) -> Vec<&TrailerEntry> {
    let mut per_scope: HashMap<String, usize> = HashMap::new();
    let mut picked = Vec::new();
    for entry in entries {
        let count = per_scope.entry(scope_key(&entry.scope)).or_default();
        if *count >= MAX_ATTEMPTS_PER_SCOPE {
            continue;
        }
        *count += 1;
        picked.push(entry);
        if picked.len() >= MAX_ATTEMPTS {
            break;
        }
    }
    picked
}

/// Le flux d'une bande-annonce LOCALE : le fichier, servi par Jellyfin au compte.
fn local_stream(context: &CoreContext, trailer_id: &str) -> Result<TrailerPreviewOutcome, Refusal> {
    let jellyfin = context.jellyfin()?;
    let access = jellyfin.access();
    let url = format!("{}/Videos/{trailer_id}/stream?Static=true", access.base_url);
    Ok(TrailerPreviewOutcome::Found {
        stream: RelayStream {
            url: with_direct_api_key(&url, access.token.as_deref().unwrap_or("")),
            hls: false,
        },
        headers: Vec::new(),
        heights: Vec::new(),
        burned_subtitles: false,
        ttl_ms: TRAILER_PREVIEW_TIMING.stream_cache_max_ms,
    })
}

/// Le rang de langue d'une version (`langRankOf`) : 0 dans la langue visée, 1 sous-titrée, 2 autre.
fn lang_rank(version: &str) -> u8 {
    match version {
        "localized" => 0,
        "subtitled" => 1,
        _ => 2,
    }
}

/// Une vidéo en ligne résolue par l'appareil : son maître dans l'adresse, ses niveaux (le départ
/// se choisit d'après la mini-carte, `previewStart`), gardée jusqu'à l'échéance de ses adresses.
fn online_stream(context: &CoreContext, resolved: &Resolved, version: &str) -> TrailerPreviewOutcome {
    let left = (resolved.expires_at - EXPIRY_MARGIN_MS - context.now_ms()) as f64;
    TrailerPreviewOutcome::Found {
        stream: stream_of(resolved, None),
        headers: stream_headers(resolved),
        heights: heights_of(&resolved.master),
        // Une VOSTFR : ses sous-titres sont dans l'image, la bande du bas n'est jamais rognée.
        burned_subtitles: version == "subtitled",
        ttl_ms: left.clamp(0.0, TRAILER_PREVIEW_TIMING.stream_cache_max_ms),
    }
}

/// L'aperçu d'un titre de la bibliothèque, servi par Jellyfin : la première entrée du catalogue
/// qui se laisse lire. Une vidéo qui n'est pas ce qu'elle annonçait (une « VF » qu'on entend en
/// anglais) n'est gardée qu'en RÉSERVE tant qu'une suivante promet mieux (`playedTrailerVersion`).
pub async fn from_library(
    context: &CoreContext,
    item_id: &str,
    lang: Option<&str>,
    retries: f64,
) -> Result<TrailerPreviewOutcome, Refusal> {
    let Some(catalog) = catalog_from_library(context, item_id, lang).await else {
        return Ok(missing(PreviewMissReason::Failed, retries));
    };
    let attempts = attempts_of(&catalog.entries);
    let mut reserve = None;
    // Ce qui a manqué : une vidéo en ligne illisible (dix minutes), ou un raté passager (redemander).
    let (mut unreadable, mut transient) = (false, false);
    for (index, entry) in attempts.iter().enumerate() {
        let yt_id = match &entry.playback {
            TrailerPlayback::Jellyfin { item_id } => return local_stream(context, item_id),
            TrailerPlayback::Youtube { yt_id } => yt_id,
            // Dailymotion (AlloCiné) n'existe qu'avec un serveur.
            TrailerPlayback::Dailymotion { .. } => continue,
        };
        match resolve(context, yt_id, lang, Purpose::Preview).await {
            Resolution::Ready(resolved) => {
                let audio = resolved.master.audio_choice.as_ref().map(|choice| choice.lang.as_str());
                let heard = played_trailer_version(&entry.version, audio, lang);
                let outcome = online_stream(context, &resolved, &heard);
                let better_later = attempts[index + 1..]
                    .iter()
                    .any(|later| lang_rank(&later.version) < lang_rank(&heard));
                if reserve.is_none() && lang_rank(&heard) > lang_rank(&entry.version) && better_later {
                    reserve = Some(outcome);
                    continue;
                }
                return Ok(outcome);
            }
            // YouTube bride l'adresse : plus aucun aperçu en ligne avant longtemps.
            Resolution::Blocked => {
                return Ok(reserve.unwrap_or_else(|| missing(PreviewMissReason::Unavailable, retries)));
            }
            Resolution::Budget { .. } => {
                return Ok(reserve.unwrap_or_else(|| missing(PreviewMissReason::RateLimited, retries)));
            }
            Resolution::Gone | Resolution::NoStream => unreadable = true,
            Resolution::Failed => transient = true,
        }
    }
    if let Some(reserve) = reserve {
        return Ok(reserve);
    }
    // Jellyfin n'a pas répondu, ou un raté passager : la carte redemande.
    let reason = if transient || !catalog.complete {
        PreviewMissReason::Failed
    } else if unreadable {
        PreviewMissReason::Unavailable
    } else {
        PreviewMissReason::NoTrailer
    };
    Ok(missing(reason, retries))
}

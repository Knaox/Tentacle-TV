//! D'où vient le FLUX que la visionneuse joue : une vidéo de la liste de la fiche, relayée par le
//! serveur (`trailerStream`), ou — pour un titre ABSENT de la bibliothèque, désigné par sa clé TMDB
//! (`movie:603`, `tv:1399` : le `subject` d'une vue d'extension) — la bande-annonce que le serveur
//! sert pour l'aperçu de ce titre (`trailerPreviewTitle`, même route que les cases). Le serveur peut
//! dire « en préparation, repasse dans N ms » : on repasse, trois fois au plus.

use std::time::Duration;

use gpui::BackgroundExecutor;
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, PlaybackProfileRequest,
    RelayHeader, RelayedPlayback, TrailerPreviewMediaType, TrailerPreviewOutcome, TrailerStreamResult,
};

/// Combien de fois un flux « en préparation » se redemande.
const TITLE_RETRIES: u32 = 3;
/// L'attente la plus longue entre deux demandes (le serveur peut en dire plus).
const MAX_RETRY_WAIT_MS: f64 = 4_000.0;

/// Un flux prêt à jouer : son adresse, ses en-têtes, et s'il est un maître HLS (dit par le moteur).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ready {
    pub url: String,
    pub headers: Vec<RelayHeader>,
    pub hls: bool,
}

/// Ce que la visionneuse lit.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Source {
    /// Une vidéo de la liste de la fiche, à relayer.
    Relay(RelayedPlayback),
    /// La bande-annonce d'un titre désigné par sa clé TMDB.
    Title {
        tmdb_id: f64,
        media_type: TrailerPreviewMediaType,
    },
    /// Une bande-annonce de la bibliothèque : son élément Jellyfin, ouvert par le moteur comme une
    /// lecture (l'adresse porte son jeton) — SANS aucun rapport : ni début, ni progression, ni arrêt.
    Local { item_id: String },
}

/// `movie:603` → (603, film) ; `tv:1399` → (1399, série) ; autre chose : rien.
pub(crate) fn title_key(key: &str) -> Option<(f64, TrailerPreviewMediaType)> {
    let (kind, id) = key.split_once(':')?;
    let media_type = match kind {
        "movie" => TrailerPreviewMediaType::Movie,
        "tv" => TrailerPreviewMediaType::Tv,
        _ => return None,
    };
    let id: u64 = id.parse().ok().filter(|id| *id > 0)?;
    Some((id as f64, media_type))
}

/// Bancs (`--features bench`) : `TENTACLE_BENCH_TRAILER_FILE` (un fichier ou une adresse, un `.m3u8` est un
/// HLS) tient lieu de flux relayé — la scène s'éprouve sans serveur ni YouTube (qui refuse après ~150 extractions).
pub(crate) fn bench_stream() -> Option<Ready> {
    #[cfg(feature = "bench")]
    if let Some(file) = std::env::var("TENTACLE_BENCH_TRAILER_FILE")
        .ok()
        .filter(|file| !file.is_empty())
    {
        // `TENTACLE_BENCH_TRAILER_HEADER=« Nom: valeur »` : un en-tête exigé, comme le jeton du relais.
        let headers = std::env::var("TENTACLE_BENCH_TRAILER_HEADER")
            .ok()
            .and_then(|line| {
                let (name, value) = line.split_once(':')?;
                Some(RelayHeader {
                    name: name.trim().to_owned(),
                    value: value.trim().to_owned(),
                })
            })
            .into_iter()
            .collect();
        let hls = file.contains(".m3u8");
        return Some(Ready {
            url: file,
            headers,
            hls,
        });
    }
    None
}

/// Le flux prêt à jouer (adresse et en-têtes), sinon rien.
pub(crate) async fn ready(client: &Client, source: Source, lang: &str, timer: &BackgroundExecutor) -> Option<Ready> {
    match source {
        Source::Local { item_id } => {
            let request = crate::session::engine::OpenRequest {
                item_id,
                media_source_id: None,
                audio_index: None,
                subtitle_index: None,
                start_seconds: 0.0,
                tier: None,
            };
            match crate::session::engine::open(client, PlaybackProfileRequest::Mpv, &request).await {
                // Le jeton est dans l'adresse ; une conversion de Jellyfin est un HLS (`session/opening.rs`).
                Ok(Ok(opening)) => Some(Ready {
                    hls: !opening.is_direct_play,
                    url: opening.stream_url,
                    headers: Vec::new(),
                }),
                _ => None,
            }
        }
        Source::Relay(playback) => {
            let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerStream { playback });
            match client.ask(intent).await {
                Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerStream(TrailerStreamResult::Ready {
                    stream,
                    headers,
                }))) => Some(Ready {
                    url: stream.url,
                    headers,
                    hls: stream.hls,
                }),
                _ => None,
            }
        }
        Source::Title { tmdb_id, media_type } => {
            for attempt in 0..=TITLE_RETRIES {
                let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreviewTitle {
                    tmdb_id,
                    media_type,
                    lang: Some(lang.to_owned()),
                    retries: f64::from(attempt),
                });
                match client.ask(intent).await {
                    Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreviewTitle(
                        TrailerPreviewOutcome::Found { stream, headers, .. },
                    ))) => {
                        return Some(Ready {
                            url: stream.url,
                            headers,
                            hls: stream.hls,
                        });
                    }
                    Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreviewTitle(
                        TrailerPreviewOutcome::Missing {
                            retry_in_ms: Some(wait),
                            ..
                        },
                    ))) if attempt < TITLE_RETRIES => {
                        let wait = wait.clamp(0.0, MAX_RETRY_WAIT_MS) as u64;
                        timer.timer(Duration::from_millis(wait)).await;
                    }
                    _ => return None,
                }
            }
            None
        }
    }
}

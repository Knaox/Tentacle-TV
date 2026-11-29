//! Une vidéo YouTube RÉSOLUE par l'appareil lui-même — la voie des
//! bandes-annonces distantes en connexion directe (aucun serveur Tentacle,
//! aucune vue web) : la demande du lecteur (`client`), le maître HLS lu et
//! réduit (`trailer_master` : H.264, UNE piste audio, jamais un doublage par
//! IA), gardé jusqu'à l'échéance de ses adresses, sous un garde-fou (`guard`).
//! Les adresses de YouTube sont signées pour l'adresse IP de l'extraction :
//! c'est l'appareil qui extrait, c'est lui qui lit.
//!
//! Ce qui ne se lit PAS ainsi (dit par `Resolution`) : une vidéo soumise à un
//! âge, privée ou « pour enfants » (aucun flux pour ce client), et tout quand
//! YouTube bride l'adresse.

pub mod client;
pub mod guard;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use serde_json::Value;

use self::client::{
    PlayerReading, REQUEST_TIMEOUT_MS, VISION, is_video_id, is_youtube_media_url, player_request, read_player,
};
use self::guard::{GuardRefusal, Purpose, YoutubeGuard};
use super::trailer_audio::primary_lang;
use super::trailer_master::{Master, parse_master};
use super::trailer_master_audio::audio_inventory;
use crate::context::CoreContext;
use crate::host::HttpRequest;

/// Les adresses expirent : une minute de marge pour une lecture qui démarre.
const EXPIRY_MARGIN_MS: i64 = 60_000;
/// Sans échéance lisible dans l'adresse : cinq heures (`parseExpiry`).
const DEFAULT_LIFETIME_MS: i64 = 5 * 3_600_000;
/// Une vidéo qui n'existe pas pour nous ne se redemande pas avant une heure ; un raté passager, quinze secondes.
const GONE_TTL_MS: i64 = 3_600_000;
const TRANSIENT_TTL_MS: i64 = 15_000;
/// Les vidéos gardées (`48 au plus`, comme le relais du serveur).
const MEMORY_LIMIT: usize = 48;
/// Une extraction de la même vidéo est déjà en vol : on l'attend, par pas, jusqu'à ce délai.
const SHARED_WAIT_STEP_MS: u64 = 150;
const SHARED_WAIT_STEPS: usize = 120;
/// Un maître pèse quelques Ko.
const MAX_MASTER_BYTES: usize = 1024 * 1024;

/// Une vidéo prête à lire.
#[derive(Debug)]
pub struct Resolved {
    pub master: Master,
    /// L'échéance des adresses (ms, heure murale).
    pub expires_at: i64,
    /// L'en-tête `User-Agent` cohérent avec l'extraction, à donner au lecteur.
    pub user_agent: &'static str,
}

/// Ce que donne une résolution.
#[derive(Clone, Debug)]
pub enum Resolution {
    Ready(Rc<Resolved>),
    /// YouTube bride l'adresse : rien avant la fin de la pause.
    Blocked,
    /// Le budget de l'heure est épuisé.
    Budget {
        retry_after_ms: i64,
    },
    /// La vidéo n'existe pas pour nous (retirée, privée, soumise à un âge).
    Gone,
    /// Aucun flux lisible pour cette vidéo.
    NoStream,
    /// Panne, réponse illisible : passager.
    Failed,
}

/// Pourquoi une extraction s'arrête.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// YouTube bride l'adresse.
    Blocked,
    Gone,
    NoStream,
    Failed,
}

/// Ce que le cœur garde de YouTube d'une demande à l'autre (en mémoire seulement).
#[derive(Default)]
pub struct YoutubeState {
    guard: YoutubeGuard,
    /// L'identifiant de visiteur que YouTube nous a donné (anonyme ; jamais écrit sur le disque).
    visitor: Option<String>,
    resolved: HashMap<String, (u64, Rc<Resolved>)>,
    failures: HashMap<String, (i64, Stop)>,
    in_flight: HashSet<String>,
    /// L'ordre d'arrivée, pour évincer la plus ancienne.
    stamp: u64,
}

/// L'échéance réelle d'une adresse signée (`?expire=123`, `/expire/123/`) ; repli à cinq heures.
pub fn parse_expiry(url: &str, now: i64) -> i64 {
    let found = url.match_indices("expire").find_map(|(at, word)| {
        let before = url[..at].chars().next_back()?;
        let rest = url[at + word.len()..].strip_prefix(['=', '/'])?;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        (matches!(before, '?' | '&' | '/') && digits > 0)
            .then(|| rest[..digits].parse::<i64>().ok())
            .flatten()
    });
    found.map_or(now + DEFAULT_LIFETIME_MS, |seconds| seconds.saturating_mul(1000))
}

fn key_of(video_id: &str, wanted: Option<&str>) -> String {
    format!("{video_id}|{}", primary_lang(wanted))
}

async fn ask_player(context: &CoreContext, video_id: &str, visitor: Option<&str>) -> Result<PlayerReading, Stop> {
    let request = player_request(&VISION, video_id, visitor);
    let response = context.host.http.send(request).await.map_err(|_| Stop::Failed)?;
    if response.status == 429 {
        return Err(Stop::Blocked);
    }
    if !response.is_success() {
        return Err(Stop::Failed);
    }
    let body: Value = response.json().ok_or(Stop::Failed)?;
    Ok(read_player(&body, visitor.is_some()))
}

/// L'extraction : la demande du lecteur (rejouée une fois avec l'identifiant de visiteur), puis le maître.
async fn extract(context: &CoreContext, video_id: &str, wanted: Option<&str>) -> Result<Resolved, Stop> {
    let known = context.read_state(|state: &YoutubeState| state.visitor.clone());
    let mut reading = ask_player(context, video_id, known.as_deref()).await?;
    if let PlayerReading::NeedsVisitor(visitor) = &reading {
        let visitor = visitor.clone();
        context.with_state(|state: &mut YoutubeState| state.visitor = Some(visitor.clone()));
        reading = ask_player(context, video_id, Some(&visitor)).await?;
    }
    let (manifest_url, format_urls) = match reading {
        PlayerReading::Ready {
            manifest_url,
            format_urls,
        } => (manifest_url, format_urls),
        PlayerReading::Blocked(_) => {
            // L'identifiant de visiteur n'a plus cours : le prochain essai en redemande un.
            context.with_state(|state: &mut YoutubeState| state.visitor = None);
            return Err(Stop::Blocked);
        }
        PlayerReading::NeedsVisitor(_) | PlayerReading::Unreadable => return Err(Stop::Failed),
        PlayerReading::Gone => return Err(Stop::Gone),
        PlayerReading::NoStream => return Err(Stop::NoStream),
    };
    let request = HttpRequest::get(manifest_url.as_str())
        .header("User-Agent", VISION.user_agent)
        .timeout(REQUEST_TIMEOUT_MS)
        .max_response(MAX_MASTER_BYTES);
    let response = context.host.http.send(request).await.map_err(|_| Stop::Failed)?;
    if response.status == 429 {
        return Err(Stop::Blocked);
    }
    if !response.is_success() {
        return Err(Stop::Failed);
    }
    let text = String::from_utf8_lossy(&response.body);
    let urls: Vec<&str> = format_urls.iter().map(String::as_str).collect();
    let inventory = audio_inventory(&urls);
    let mut master = parse_master(&text, &manifest_url, wanted, inventory.as_ref()).ok_or(Stop::NoStream)?;
    // Jamais une adresse hors de YouTube donnée au lecteur.
    master
        .variants
        .retain(|variant| is_youtube_media_url(&variant.upstream));
    master.audio.retain(|track| is_youtube_media_url(&track.upstream));
    if master.variants.is_empty() {
        return Err(Stop::NoStream);
    }
    Ok(Resolved {
        master,
        expires_at: parse_expiry(&manifest_url, context.now_ms()),
        user_agent: VISION.user_agent,
    })
}

fn resolution_of(stop: Stop) -> Resolution {
    match stop {
        Stop::Blocked => Resolution::Blocked,
        Stop::Gone => Resolution::Gone,
        Stop::NoStream => Resolution::NoStream,
        Stop::Failed => Resolution::Failed,
    }
}

fn remember(state: &mut YoutubeState, key: String, resolved: Rc<Resolved>, now: i64) {
    state
        .resolved
        .retain(|_, (_, kept)| kept.expires_at - EXPIRY_MARGIN_MS > now);
    if state.resolved.len() >= MEMORY_LIMIT
        && let Some(oldest) = state
            .resolved
            .iter()
            .min_by_key(|(_, (stamp, _))| *stamp)
            .map(|(key, _)| key.clone())
    {
        state.resolved.remove(&oldest);
    }
    state.stamp += 1;
    let stamp = state.stamp;
    state.resolved.insert(key, (stamp, resolved));
}

/// La vidéo `video_id`, prête à lire dans la langue `wanted` (un doublage humain dans cette
/// langue, sinon l'originale). Une vidéo déjà résolue ne redemande rien ; deux demandes
/// simultanées partagent l'extraction.
pub async fn resolve(context: &CoreContext, video_id: &str, wanted: Option<&str>, purpose: Purpose) -> Resolution {
    if !is_video_id(video_id) {
        return Resolution::Gone;
    }
    let key = key_of(video_id, wanted);
    for _ in 0..SHARED_WAIT_STEPS {
        if !context.read_state(|state: &YoutubeState| state.in_flight.contains(&key)) {
            break;
        }
        context.timers.wait(SHARED_WAIT_STEP_MS).await;
    }
    let now = context.now_ms();
    let known = context.with_state(|state: &mut YoutubeState| {
        if let Some((_, resolved)) = state.resolved.get(&key)
            && resolved.expires_at - EXPIRY_MARGIN_MS > now
        {
            return Some(Resolution::Ready(resolved.clone()));
        }
        if let Some((until, stop)) = state.failures.get(&key).copied() {
            if until > now {
                return Some(resolution_of(stop));
            }
            state.failures.remove(&key);
        }
        match state.guard.take(purpose, now) {
            Ok(()) => {
                state.in_flight.insert(key.clone());
                None
            }
            Err(GuardRefusal::Blocked { .. }) => Some(Resolution::Blocked),
            Err(GuardRefusal::Budget { retry_after_ms }) => Some(Resolution::Budget { retry_after_ms }),
        }
    });
    if let Some(known) = known {
        return known;
    }
    let outcome = extract(context, video_id, wanted).await;
    let now = context.now_ms();
    context.with_state(|state: &mut YoutubeState| {
        state.in_flight.remove(&key);
        match outcome {
            Ok(resolved) => {
                state.guard.success();
                let resolved = Rc::new(resolved);
                remember(state, key, resolved.clone(), now);
                Resolution::Ready(resolved)
            }
            Err(Stop::Blocked) => {
                state.guard.trip(now);
                Resolution::Blocked
            }
            Err(stop) => {
                let ttl = if stop == Stop::Failed {
                    TRANSIENT_TTL_MS
                } else {
                    GONE_TTL_MS
                };
                state.failures.retain(|_, (until, _)| *until > now);
                state.failures.insert(key, (now + ttl, stop));
                resolution_of(stop)
            }
        }
    })
}

/// La piste qu'on ENTEND d'une vidéo déjà résolue pour cette langue (sa langue) ; `None` : pas
/// résolue, ou une seule piste (rien à en dire).
pub fn held_audio_lang(context: &CoreContext, video_id: &str, wanted: Option<&str>) -> Option<String> {
    let key = key_of(video_id, wanted);
    context.read_state(|state: &YoutubeState| {
        let (_, resolved) = state.resolved.get(&key)?;
        resolved.master.audio_choice.as_ref().map(|choice| choice.lang.clone())
    })
}

//! La mesure du débit FAITE et TENUE par le cœur — ce que `bitrateMeasure.ts`
//! et `itemBitrate.ts` (api-client) tenaient dans leurs variables de module :
//! la dernière mesure et sa voie, la mesure en vol (une seule à la fois,
//! partagée), et le titre qui la possède.
//!
//! Le témoin part par le client Jellyfin de la session, donc sur la voie du
//! MODE : Jellyfin lui-même en direct, le proxy du serveur Tentacle sinon.
//! Le réseau du cœur ne rend une réponse qu'avec son corps ENTIER : la mesure
//! est toujours la mesure tamponnée (`BitrateMeasureMode::Buffered`).
//!
//! ⚠️ Le témoin part SANS l'échelle de reprises du client Jellyfin (une
//! reprise compterait son attente dans le débit) : la requête est bâtie ici,
//! avec les en-têtes de la voie, et envoyée une fois — comme le `fetch` nu du
//! TypeScript.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bitrate_measure::{
    BITRATE_TEST_TIMEOUT_MS, BitrateMeasureMode, BitrateMeasureRun, BitrateMeasured, BitrateSample, bitrate_route_key,
    cached_bitrate,
};
use super::item_bitrate::{ItemBitrateOwner, ItemBitratePlan, REMEASURE_WAIT_MS, RemeasureOutcome, remeasured_bitrate};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::sync::{SlotReceiver, SlotSender, slot};
use crate::host::{HttpRequest, TransportError};
use crate::jellyfin::{JellyfinClient, JellyfinRoute, auth_header};
use crate::playback::PlaybackEvent;
use crate::playback::js_number::js_number_string;

const BITRATE_TEST_PATH: &str = "/Playback/BitrateTest";
/// Les en-têtes du proxy Tentacle (`JELLYFIN_AUTH_HEADER`, `JELLYFIN_TOKEN_HEADER`).
const PROXY_AUTH_HEADER: &str = "X-Emby-Authorization";
const PROXY_TOKEN_HEADER: &str = "X-Emby-Token";

/// La mesure en vol : sa voie, et ceux qui attendent son résultat.
struct InFlight {
    route: String,
    waiters: Vec<SlotSender<Option<f64>>>,
}

/// La mesure du débit dans le cœur : une case (`context.with_state`).
#[derive(Default)]
pub struct PlaybackBitrate {
    measured: Option<BitrateMeasured>,
    in_flight: Option<InFlight>,
    owner: ItemBitrateOwner,
}

/// Le débit qui vaut pour un titre.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackItemBitrate {
    /// En bits/s ; `null` : aucune mesure — aucun plafond.
    pub bitrate: Option<f64>,
    /// Un autre titre possédait la mesure : elle a été refaite (ou tentée).
    pub remeasured: bool,
}

/// La voie à mesurer : celle du client Jellyfin de la session.
struct MeasureRoute {
    key: String,
    client: JellyfinClient,
}

fn route_of(context: &CoreContext) -> Option<MeasureRoute> {
    let client = context.jellyfin().ok()?;
    let access = client.access();
    let key = match access.route {
        JellyfinRoute::Direct => bitrate_route_key(Some(&access.base_url)),
        JellyfinRoute::TentacleProxy => bitrate_route_key(None),
    };
    Some(MeasureRoute { key, client })
}

fn now_of(context: &CoreContext) -> f64 {
    context.now_ms() as f64
}

/// La durée de la requête à la réponse ENTIÈRE ; hors délai, ou en échec.
async fn whole_response(context: &CoreContext, client: &JellyfinClient, size: f64) -> BitrateSample {
    let access = client.access();
    let identity = auth_header(&access.identity, access.token.as_deref());
    // Le délai est une durée entière et positive : la conversion est exacte.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (timeout_ms, timeout_wait) = (BITRATE_TEST_TIMEOUT_MS as u32, BITRATE_TEST_TIMEOUT_MS as u64);
    let mut request = HttpRequest::get(client.url(BITRATE_TEST_PATH, &[("size", js_number_string(size))]))
        .timeout(timeout_ms)
        .credentials(access.with_credentials);
    request = match (access.route, access.token.as_deref()) {
        (JellyfinRoute::Direct, _) => request.header("Authorization", identity),
        (JellyfinRoute::TentacleProxy, Some(token)) => request
            .header(PROXY_AUTH_HEADER, identity)
            .header(PROXY_TOKEN_HEADER, token),
        (JellyfinRoute::TentacleProxy, None) => request.header(PROXY_AUTH_HEADER, identity),
    };
    let started = now_of(context);
    let answer = context
        .timers
        .timeout(timeout_wait, context.host.http.send(request))
        .await;
    let elapsed = now_of(context) - started;
    match answer {
        // Une réponse arrivée après le délai est une réponse hors délai : la minuterie aurait gagné.
        Err(_) | Ok(Err(TransportError::Timeout)) => BitrateSample::TimedOut,
        Ok(_) if elapsed >= BITRATE_TEST_TIMEOUT_MS => BitrateSample::TimedOut,
        Ok(Ok(response)) if response.is_success() => BitrateSample::Seconds {
            seconds: elapsed / 1_000.0,
        },
        Ok(_) => BitrateSample::Failed,
    }
}

/// Rejoint la mesure en vol (même d'une autre voie, comme le TypeScript), ou
/// en lance une en tâche de fond : elle va au bout même si personne ne l'attend.
fn join_or_start(context: &CoreContext, route: MeasureRoute) -> SlotReceiver<Option<f64>> {
    let (sender, receiver) = slot();
    let start = context.with_state(|state: &mut PlaybackBitrate| match state.in_flight.as_mut() {
        Some(flight) => {
            flight.waiters.push(sender);
            false
        }
        None => {
            state.in_flight = Some(InFlight {
                route: route.key.clone(),
                waiters: vec![sender],
            });
            true
        }
    });
    if start {
        let background = context.clone();
        context.tasks.spawn(async move {
            let mut run = BitrateMeasureRun::new(BitrateMeasureMode::Buffered);
            while let Some(size) = run.next_request() {
                run.record(whole_response(&background, &route.client, size).await);
            }
            let bps = run.result();
            let at = now_of(&background);
            let waiters = background.with_state(|state: &mut PlaybackBitrate| {
                if let Some(bps) = bps {
                    state.measured = Some(BitrateMeasured {
                        bps,
                        at,
                        route: route.key.clone(),
                    });
                }
                state.in_flight.take().map(|flight| flight.waiters)
            });
            for waiter in waiters.unwrap_or_default() {
                waiter.fill(bps);
            }
        });
    }
    receiver
}

/// La dernière mesure, si elle est fraîche et prise sur la voie de la session.
pub fn cached_bitrate_now(context: &CoreContext) -> Option<f64> {
    let route = route_of(context).map(|route| route.key);
    let now = now_of(context);
    context.read_state(|state: &PlaybackBitrate| cached_bitrate(state.measured.as_ref(), route.as_deref(), now))
}

/// Mesure le débit, sauf mesure fraîche sur cette voie ; une mesure déjà en
/// vol est partagée. Rien : pas de session, ou la mesure a échoué.
pub async fn measure_bitrate(context: &CoreContext) -> Option<f64> {
    let route = route_of(context)?;
    if let Some(fresh) = cached_bitrate_now(context) {
        return Some(fresh);
    }
    join_or_start(context, route).await.flatten()
}

/// Lance la mesure en tâche de fond si le cache est froid. Une mesure d'une
/// AUTRE voie en vol : la nouvelle est enchaînée derrière au lieu d'être perdue.
pub fn prime_bitrate(context: &CoreContext) {
    let Some(route) = route_of(context) else {
        return;
    };
    let now = now_of(context);
    let chained = context.with_state(|state: &mut PlaybackBitrate| match state.in_flight.as_mut() {
        Some(flight) if flight.route != route.key => {
            let (sender, receiver) = slot();
            flight.waiters.push(sender);
            Some(Some(receiver))
        }
        Some(_) => Some(None),
        None if cached_bitrate(state.measured.as_ref(), Some(&route.key), now).is_some() => Some(None),
        None => None,
    });
    match chained {
        Some(None) => {}
        Some(Some(other_route)) => {
            let background = context.clone();
            context.tasks.spawn(async move {
                other_route.await;
                prime_bitrate(&background);
            });
        }
        // Personne n'attend le résultat : la tâche de fond le garde.
        None => drop(join_or_start(context, route)),
    }
}

/// Le titre doit-il attendre une nouvelle mesure avant de choisir son flux ?
pub fn item_bitrate_pending(context: &CoreContext, item_id: &str) -> bool {
    context.read_state(|state: &PlaybackBitrate| state.owner.pending_for(item_id))
}

/// Oublie le propriétaire de la mesure (changement de serveur).
pub fn reset_item_bitrate(context: &CoreContext) {
    context.with_state(|state: &mut PlaybackBitrate| state.owner.reset());
}

/// La mesure qui vaut pour ce titre : celle en cache s'il en est le
/// propriétaire (ou s'il est le premier lu), sinon une NOUVELLE, attendue au
/// plus `max_wait_ms` — l'ancienne servant de repli.
pub async fn bitrate_for_item(context: &CoreContext, item_id: &str, max_wait_ms: Option<f64>) -> PlaybackItemBitrate {
    let plan = context.with_state(|state: &mut PlaybackBitrate| state.owner.claim(item_id));
    let previous = cached_bitrate_now(context);
    if plan == ItemBitratePlan::UseCached {
        return PlaybackItemBitrate {
            bitrate: previous,
            remeasured: false,
        };
    }
    let max_wait = max_wait_ms.unwrap_or(REMEASURE_WAIT_MS).max(0.0);
    let started = now_of(context);
    let outcome = match route_of(context) {
        // Sans session, la mesure ne peut pas partir : elle a échoué.
        None => RemeasureOutcome::Measured { bitrate: None },
        Some(route) => {
            // Refaite MAINTENANT, même si le cache est frais — il n'est pas vidé : tant
            // que la nouvelle n'est pas arrivée, l'ancienne reste lue (`remeasureBitrate`).
            let fresh = join_or_start(context, route);
            // Une durée entière et positive : la conversion est exacte.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let waited = context.timers.timeout(max_wait.ceil() as u64, fresh).await;
            match waited {
                // Arrivée après le délai : la minuterie aurait gagné, l'ancienne sert de repli.
                Ok(bitrate) if now_of(context) - started < max_wait => RemeasureOutcome::Measured {
                    bitrate: bitrate.flatten(),
                },
                _ => RemeasureOutcome::TimedOut,
            }
        }
    };
    context.with_state(|state: &mut PlaybackBitrate| state.owner.settle(item_id));
    // La fin d'une remesure se dit : les lecteurs qui retenaient leur flux le lâchent.
    context.events.emit(&Event::Playback(PlaybackEvent::ItemBitrateSettled {
        item_id: item_id.to_owned(),
    }));
    PlaybackItemBitrate {
        bitrate: remeasured_bitrate(outcome, previous),
        remeasured: true,
    }
}

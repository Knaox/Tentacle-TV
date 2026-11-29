//! Une adresse TAPÉE : ses candidats (`candidates`) essayés trois à la fois
//! par `/System/Info/Public` (3,5 s chacun), notés (`rank`), le meilleur
//! retenu — et l'appareil s'en souvient (`accounts::direct::server_seen`) :
//! il sera proposé au prochain écran de connexion, avant toute découverte.

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::Poll;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::candidates::address_candidates;
use super::rank::{AddressScore, MIN_JELLYFIN_VERSION, ProbeOutcome, best, score};
use crate::accounts::direct::{ServerSeen, server_seen};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpRequest;

/// Le délai d'un essai (le SDK Kotlin).
const PROBE_TIMEOUT_MS: u32 = 3_500;
/// Les essais menés de front.
const PROBES_AT_ONCE: usize = 3;

/// Ce qu'un candidat a donné — l'écran le dit quand rien n'est retenu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectTriedAddress")]
pub struct TriedAddress {
    pub url: String,
    pub score: AddressScore,
    /// La cause, quand l'adresse ne vaut rien : `timeout`, `unreachable`,
    /// `tls`, `http_status`, `not_jellyfin`, `jellyfin_starting`, `jellyfin_too_old`.
    pub cause: Option<String>,
    /// La version lue, quand c'est un Jellyfin.
    pub version: Option<String>,
}

/// Le serveur retenu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectFoundJellyfin")]
pub struct FoundJellyfin {
    pub url: String,
    pub server_id: String,
    pub name: Option<String>,
    pub version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectFoundServer")]
pub struct FoundServer {
    pub found: Option<FoundJellyfin>,
    pub tried: Vec<TriedAddress>,
    /// La plus ancienne version acceptée, pour le dire en mots (« 10.10.0 »).
    pub min_version: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawInfo {
    id: Option<String>,
    version: Option<String>,
    server_name: Option<String>,
    product_name: Option<String>,
}

/// Essaie une adresse : ce qu'elle a répondu, et en combien de temps.
async fn probe(context: &CoreContext, url: &str) -> ProbeOutcome {
    let started = context.host.clock.monotonic_ms();
    let request = HttpRequest::get(format!("{url}/System/Info/Public"))
        .header("Accept", "application/json")
        .timeout(PROBE_TIMEOUT_MS);
    let response = match context.host.http.send(request).await {
        Ok(response) => response,
        Err(error) => return ProbeOutcome::Failed(error.code()),
    };
    if !response.is_success() {
        return ProbeOutcome::Failed("http_status");
    }
    let Ok(info) = serde_json::from_slice::<RawInfo>(&response.body) else {
        return ProbeOutcome::Failed("not_jellyfin");
    };
    ProbeOutcome::Answered {
        id: info.id,
        name: info.server_name,
        version: info.version,
        product: info.product_name,
        elapsed_ms: context.host.clock.monotonic_ms().saturating_sub(started),
    }
}

/// Mène des essais de front, et rend leurs issues dans l'ordre (`Promise.all`).
async fn join<'a, T>(mut futures: Vec<Pin<Box<dyn Future<Output = T> + 'a>>>) -> Vec<T> {
    let mut done: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    poll_fn(|cx| {
        let mut pending = false;
        for (future, slot) in futures.iter_mut().zip(done.iter_mut()) {
            if slot.is_none() {
                match future.as_mut().poll(cx) {
                    Poll::Ready(value) => *slot = Some(value),
                    Poll::Pending => pending = true,
                }
            }
        }
        if pending { Poll::Pending } else { Poll::Ready(()) }
    })
    .await;
    done.into_iter().flatten().collect()
}

pub(super) fn min_version_text() -> String {
    MIN_JELLYFIN_VERSION.map(|part| part.to_string()).join(".")
}

/// `connect/findServer` : refus `invalid_url` si la saisie n'est pas une adresse.
/// Le Jellyfin retenu, l'appareil s'en souvient.
pub async fn find_server(context: &CoreContext, address: &str) -> Result<FoundServer, Refusal> {
    let located = locate_jellyfin(context, address).await?;
    remember(context, &located).await?;
    Ok(located)
}

/// L'appareil se souvient du Jellyfin retenu : il sera proposé avant toute découverte.
pub(super) async fn remember(context: &CoreContext, located: &FoundServer) -> Result<(), Refusal> {
    if let Some(found) = &located.found {
        let seen = ServerSeen {
            server_id: &found.server_id,
            url: &found.url,
            name: found.name.as_deref(),
            version: found.version.as_deref(),
        };
        server_seen(context, &seen).await?;
    }
    Ok(())
}

/// Les candidats d'une adresse essayés, le meilleur retenu — SANS rien
/// retenir sur l'appareil (`identify` ne garde un Jellyfin que s'il l'emporte).
pub(super) async fn locate_jellyfin(context: &CoreContext, address: &str) -> Result<FoundServer, Refusal> {
    let candidates = address_candidates(address);
    if candidates.is_empty() {
        return Err(Refusal("invalid_url"));
    }
    let mut outcomes = Vec::new();
    let mut scores = Vec::new();
    for batch in candidates.chunks(PROBES_AT_ONCE) {
        let probes = batch
            .iter()
            .map(|url| Box::pin(probe(context, url)) as Pin<Box<dyn Future<Output = ProbeOutcome> + '_>>)
            .collect();
        for outcome in join(probes).await {
            scores.push(score(&outcome).0);
            outcomes.push(outcome);
        }
        // Un excellent trouvé : inutile d'essayer les suivants.
        if scores.contains(&AddressScore::Great) {
            break;
        }
    }
    let tried = outcomes
        .iter()
        .zip(&candidates)
        .map(|(outcome, url)| {
            let (score, cause) = score(outcome);
            TriedAddress {
                url: url.clone(),
                score,
                cause: cause.map(str::to_owned),
                version: match outcome {
                    ProbeOutcome::Answered { version, .. } => version.clone(),
                    ProbeOutcome::Failed(_) => None,
                },
            }
        })
        .collect();
    let found = best(&scores).and_then(|at| match &outcomes[at] {
        ProbeOutcome::Answered { id, name, version, .. } => Some(FoundJellyfin {
            url: candidates[at].clone(),
            server_id: id.clone()?,
            name: name.clone(),
            version: version.clone(),
        }),
        ProbeOutcome::Failed(_) => None,
    });
    Ok(FoundServer {
        found,
        tried,
        min_version: min_version_text(),
    })
}

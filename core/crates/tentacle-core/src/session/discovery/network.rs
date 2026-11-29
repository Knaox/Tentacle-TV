//! Les serveurs à PROPOSER : ceux que l'appareil connaît, puis ceux que le
//! réseau local annonce — chaque Jellyfin répond à « who is JellyfinServer? »
//! (UDP 7359) par `{"Address","Id","Name","EndpointAddress"}`.
//!
//! Ce que font les clients officiels : écoute bornée (Swiftfin 5 s, le SDK
//! Kotlin 500 ms par lecture), 15 serveurs au plus, dédoublonnés par `Id`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{OfferedServer, OfferedServers};
use crate::accounts::direct::{DirectServer, known_servers};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::Datagram;

/// Le port où Jellyfin écoute la découverte.
pub const DISCOVERY_PORT: u16 = 7359;
const MESSAGE: &[u8] = b"who is JellyfinServer?";
const DEFAULT_LISTEN_MS: u32 = 2_500;
const MAX_LISTEN_MS: u32 = 8_000;
/// Le plus de serveurs retenus d'une découverte (le SDK Kotlin).
const MAX_SERVERS: usize = 15;
/// Une réponse plus longue n'est pas celle d'un Jellyfin.
pub const MAX_REPLY_BYTES: usize = 2_048;

/// Un Jellyfin qui a répondu sur le réseau local.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectNetworkServer")]
pub struct NetworkServer {
    pub server_id: String,
    pub name: Option<String>,
    pub address: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Reply {
    address: Option<String>,
    id: Option<String>,
    name: Option<String>,
}

/// Lit les réponses reçues : une par serveur (la première), dans l'ordre
/// d'arrivée ; une réponse illisible, sans `Id` ou sans adresse http(s) est écartée.
pub fn read_replies(replies: &[Datagram]) -> Vec<NetworkServer> {
    let mut servers: Vec<NetworkServer> = Vec::new();
    for datagram in replies {
        if datagram.payload.len() > MAX_REPLY_BYTES {
            continue;
        }
        let Ok(reply) = serde_json::from_slice::<Reply>(&datagram.payload) else {
            continue;
        };
        let (Some(id), Some(address)) = (reply.id.filter(|id| !id.trim().is_empty()), reply.address) else {
            continue;
        };
        let address = address.trim().trim_end_matches('/').to_owned();
        let lower = address.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            continue;
        }
        if servers.iter().any(|known| same_id(&known.server_id, &id)) || servers.len() >= MAX_SERVERS {
            continue;
        }
        servers.push(NetworkServer {
            server_id: id,
            name: reply.name.filter(|name| !name.trim().is_empty()),
            address,
        });
    }
    servers
}

/// Deux identifiants de serveur égaux, sans casse ni tirets (`accounts::direct`).
fn same_id(a: &str, b: &str) -> bool {
    let tidy = |id: &str| id.replace('-', "").to_ascii_lowercase();
    tidy(a) == tidy(b)
}

/// Diffuse la question et lit les réponses ; `None` si l'hôte ne sait pas diffuser.
async fn search_network(context: &CoreContext, listen_ms: u32) -> Option<Vec<NetworkServer>> {
    let probe = context.host.datagrams.clone()?;
    let replies = probe
        .broadcast(DISCOVERY_PORT, MESSAGE, listen_ms, MAX_SERVERS * 2)
        .await
        .ok()?;
    Some(read_replies(&replies))
}

/// Les connus d'abord (le plus récent en tête), puis les nouveaux du réseau.
pub fn merge(known: Vec<DirectServer>, network: &[NetworkServer]) -> Vec<OfferedServer> {
    let mut offered: Vec<OfferedServer> = known
        .into_iter()
        .map(|server| OfferedServer {
            on_network: network.iter().any(|seen| same_id(&seen.server_id, &server.server_id)),
            server_id: server.server_id,
            name: server.name,
            address: server.server_url,
            version: server.version,
            known: true,
            accounts: server.accounts,
        })
        .collect();
    for seen in network {
        if offered.iter().any(|server| same_id(&server.server_id, &seen.server_id)) {
            continue;
        }
        offered.push(OfferedServer {
            server_id: seen.server_id.clone(),
            name: seen.name.clone(),
            address: seen.address.clone(),
            version: None,
            known: false,
            on_network: true,
            accounts: 0,
        });
    }
    offered
}

/// `connect/discover`.
pub async fn offered(context: &CoreContext, listen_ms: Option<u32>) -> Result<OfferedServers, Refusal> {
    let listen_ms = listen_ms.unwrap_or(DEFAULT_LISTEN_MS).clamp(200, MAX_LISTEN_MS);
    let network = search_network(context, listen_ms).await;
    let known = known_servers(context).await?;
    Ok(OfferedServers {
        network_searched: network.is_some(),
        servers: merge(known, network.as_deref().unwrap_or_default()),
    })
}

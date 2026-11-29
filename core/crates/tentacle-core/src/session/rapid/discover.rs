//! TROUVER SON SERVEUR TENTACLE sur le réseau local, sans relais ni adresse à
//! taper — le pendant de la découverte de Jellyfin (`session::discovery`).
//!
//! Mesuré le 24/11 (Docker 29.2.1, `vague4f/rapide/CONCEPTION.md` § 5) : derrière
//! un pont Docker — les deux piles officielles —, une question DIFFUSÉE arrive au
//! conteneur mais la réponse ne ressort pas ; une question envoyée DIRECTEMENT à
//! la machine passe. Et l'adresse qu'un conteneur croit avoir ne vaut rien
//! dehors. D'où l'échelle :
//!
//! 1. « who is TentacleServer? » sur le port UDP 7360 : en diffusion ET à
//!    chaque adresse du sous-réseau de l'appareil (`DatagramProbe::sweep`) ;
//! 2. de chaque réponse, seuls comptent l'adresse D'OÙ elle vient et le PORT
//!    annoncé ; la piste est VÉRIFIÉE par `GET /api/config` (c'est un serveur
//!    Tentacle, son identifiant est celui annoncé) avant d'être montrée ;
//! 3. rien trouvé — un serveur d'AVANT ne répond pas : la même question à
//!    Jellyfin (7359), puis un essai du port par défaut des piles sur chaque
//!    machine où un Jellyfin a répondu.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{Datagram, HttpRequest};

/// Le port où un serveur Tentacle écoute la détection (`discoveryResponder.ts`).
pub const RAPID_DISCOVERY_PORT: u16 = 7360;
const QUESTION: &[u8] = b"who is TentacleServer?";
const JELLYFIN_PORT: u16 = 7359;
const JELLYFIN_QUESTION: &[u8] = b"who is JellyfinServer?";
/// Le port HTTP par défaut des piles officielles (`TENTACLE_PORT`).
const DEFAULT_HTTP_PORT: u16 = 3000;
const DEFAULT_LISTEN_MS: u32 = 2_500;
const MAX_LISTEN_MS: u32 = 8_000;
const MAX_SERVERS: usize = 8;
const MAX_REPLY_BYTES: usize = 2_048;
const VERIFY_TIMEOUT_MS: u32 = 3_000;
const CAPABILITY: &str = "account.quickConnect";

/// Un serveur Tentacle trouvé sur le réseau local, VÉRIFIÉ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidServer {
    /// Son identifiant public (vide pour un serveur d'avant, qui n'en dit pas).
    pub server_id: String,
    pub name: Option<String>,
    /// L'adresse à employer : celle d'où il a répondu, au port qu'il annonce.
    pub address: String,
    pub version: Option<String>,
    /// Il sait faire la connexion rapide ; sinon : le jumelage d'avant, ou le mot de passe.
    pub quick_connect: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidServers {
    pub servers: Vec<RapidServer>,
    /// Faux : l'hôte n'a pas d'UDP (ou n'a pas pu émettre) — l'adresse se tape, ou le relais.
    pub network_searched: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Reply {
    id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    port: Option<u32>,
}

/// Une piste : l'adresse d'où vient la réponse, le port annoncé, ce qu'elle dit d'elle.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Lead {
    pub address: String,
    pub server_id: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
}

fn http_address(from: &str, port: u16) -> String {
    // Une adresse IPv6 s'écrit entre crochets dans une URL.
    if from.contains(':') {
        format!("http://[{from}]:{port}")
    } else {
        format!("http://{from}:{port}")
    }
}

/// Lit les réponses à la question de Tentacle : une par adresse, celles qui ont un identifiant et un port.
pub(super) fn read_leads(replies: &[Datagram]) -> Vec<Lead> {
    let mut leads: Vec<Lead> = Vec::new();
    for datagram in replies {
        if datagram.payload.len() > MAX_REPLY_BYTES {
            continue;
        }
        let Ok(reply) = serde_json::from_slice::<Reply>(&datagram.payload) else {
            continue;
        };
        let (Some(id), Some(port)) = (reply.id.filter(|id| !id.trim().is_empty()), reply.port) else {
            continue;
        };
        let Some(port) = u16::try_from(port).ok().filter(|port| *port != 0) else {
            continue;
        };
        let address = http_address(&datagram.from, port);
        if leads.iter().any(|lead| lead.address == address) || leads.len() >= MAX_SERVERS {
            continue;
        }
        leads.push(Lead {
            address,
            server_id: Some(id),
            name: reply.name.filter(|name| !name.trim().is_empty()),
            version: reply.version,
        });
    }
    leads
}

/// Vérifie une piste par `GET /api/config` : un serveur Tentacle, et — s'il a dit
/// son identifiant — bien celui-là. Rien : ce n'est pas lui.
async fn verify(context: &CoreContext, lead: Lead) -> Option<RapidServer> {
    let request = HttpRequest::get(format!("{}/api/config", lead.address)).timeout(VERIFY_TIMEOUT_MS);
    let response = context
        .host
        .http
        .send(request)
        .await
        .ok()
        .filter(|response| response.is_success())?;
    let config: Value = response.json()?;
    // Ce que tout serveur Tentacle dit de lui, d'avant comme d'aujourd'hui.
    let version = config.get("version").and_then(Value::as_str)?;
    if config.get("brandName").and_then(Value::as_str) != Some("Tentacle TV") {
        return None;
    }
    let server_id = config.get("serverId").and_then(Value::as_str).unwrap_or_default();
    if lead
        .server_id
        .as_deref()
        .is_some_and(|announced| announced != server_id)
    {
        return None;
    }
    let quick_connect = config
        .get("capabilities")
        .and_then(Value::as_array)
        .is_some_and(|keys| keys.iter().any(|key| key.as_str() == Some(CAPABILITY)))
        && config
            .pointer("/features/quickConnect/enabled")
            .and_then(Value::as_bool)
            == Some(true);
    Some(RapidServer {
        server_id: server_id.to_owned(),
        name: lead
            .name
            .or_else(|| config.get("serverName").and_then(Value::as_str).map(str::to_owned)),
        address: lead.address,
        version: Some(version.to_owned()),
        quick_connect,
    })
}

async fn verified(context: &CoreContext, leads: Vec<Lead>) -> Vec<RapidServer> {
    let mut servers: Vec<RapidServer> = Vec::new();
    for lead in leads {
        if let Some(server) = verify(context, lead).await
            && !servers.iter().any(|known| {
                known.address == server.address || (!server.server_id.is_empty() && known.server_id == server.server_id)
            })
        {
            servers.push(server);
        }
    }
    servers
}

/// `rapid/discover`.
pub async fn discover(context: &CoreContext, listen_ms: Option<u32>) -> Result<RapidServers, Refusal> {
    let listen_ms = listen_ms.unwrap_or(DEFAULT_LISTEN_MS).clamp(200, MAX_LISTEN_MS);
    let Some(probe) = context.host.datagrams.clone() else {
        return Ok(RapidServers {
            servers: Vec::new(),
            network_searched: false,
        });
    };
    let Ok(replies) = probe
        .sweep(RAPID_DISCOVERY_PORT, QUESTION, listen_ms, MAX_SERVERS * 2)
        .await
    else {
        return Ok(RapidServers {
            servers: Vec::new(),
            network_searched: false,
        });
    };
    let mut servers = verified(context, read_leads(&replies)).await;
    if servers.is_empty() {
        // Un serveur d'avant ne répond pas : là où un Jellyfin répond, le port par défaut des piles.
        let jellyfin = probe
            .sweep(JELLYFIN_PORT, JELLYFIN_QUESTION, listen_ms.min(1_500), MAX_SERVERS * 2)
            .await;
        let mut leads: Vec<Lead> = Vec::new();
        for datagram in jellyfin.unwrap_or_default() {
            let address = http_address(&datagram.from, DEFAULT_HTTP_PORT);
            if !leads.iter().any(|lead| lead.address == address) && leads.len() < MAX_SERVERS {
                leads.push(Lead {
                    address,
                    server_id: None,
                    name: None,
                    version: None,
                });
            }
        }
        servers = verified(context, leads).await;
    }
    Ok(RapidServers {
        servers,
        network_searched: true,
    })
}

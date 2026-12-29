//! TROUVER UN JELLYFIN comme les clients officiels (Swiftfin,
//! jellyfin-androidtv, SDK Kotlin — relevé dans leurs sources le 12/11,
//! `coeur/rapports/notes-partagees/axe7-connexion-vrais-clients-jellyfin.md`).
//! Domaine de la porte `connect` ; c'est l'écran de connexion directe qui
//! l'appelle (TV, mobile, bureau — jamais le web).
//!
//! - `discover` : les serveurs que l'appareil CONNAÎT d'abord (mémoire des
//!   comptes, `accounts::direct`), puis ceux que le réseau local annonce
//!   (« who is JellyfinServer? » diffusé sur le port UDP 7359, par le service
//!   de l'hôte `host::DatagramProbe`) ;
//! - `findServer` : une adresse TAPÉE, complétée (`candidates`), chaque
//!   candidat essayé par `/System/Info/Public` et noté (`rank`) — la
//!   meilleure est retenue et l'appareil s'en souvient ;
//! - `identify` : le champ unique « Jellyfin ou Tentacle » — l'adresse essayée
//!   comme serveur Tentacle ET comme Jellyfin, ce qu'elle est (`identify`) ;
//! - `publicUsers` : les comptes que le serveur montre (`/Users/Public`) ;
//! - `quickConnectEnabled` : Quick Connect est-il ouvert (`/QuickConnect/Enabled`) ?
//! - `failureWords` : ce qui n'a pas marché, en mots (`words`).
//!
//! Se connecter ensuite, c'est la session (`session/loginDirect`,
//! `session/quickConnectStart`) puis `accounts/directRemember`.

mod candidates;
mod entry;
mod entry_start;
#[cfg(test)]
mod entry_tests;
mod find;
mod identify;
#[cfg(test)]
mod identify_tests;
mod network;
mod public;
mod rank;
mod words;

/// Le direct existe-t-il ici (compilé, plateforme) ? Lu aussi par l'écran des nouveautés.
pub(crate) use identify::direct_offered_here;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use candidates::address_candidates;
pub use entry::Entry;
pub use entry_start::EntryStart;
pub use find::{FoundServer, TriedAddress};
pub use identify::{AddressKind, Identified, JellyfinProblem};
pub use network::{DISCOVERY_PORT, NetworkServer};
pub use public::PublicUser;
pub use rank::{AddressScore, MIN_JELLYFIN_VERSION};
pub use words::{Failure, FailureWords, Place, Words};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::direct_gate;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum ConnectIntent {
    /// Les serveurs connus de l'appareil, puis ceux du réseau local.
    #[serde(rename = "discover", rename_all = "camelCase")]
    Discover {
        /// Le temps d'écoute des réponses (2,5 s par défaut, 8 s au plus).
        #[serde(default)]
        listen_ms: Option<u32>,
    },
    /// Une adresse tapée : ses candidats essayés, le meilleur retenu.
    #[serde(rename = "findServer")]
    FindServer { address: String },
    /// Le champ unique « Jellyfin ou Tentacle » : ce qu'est l'adresse.
    #[serde(rename = "identify")]
    Identify { address: String },
    /// Par où commence la connexion : le serveur Tentacle déjà réglé, ou le champ unique.
    #[serde(rename = "entry")]
    Entry,
    /// Les comptes que ce Jellyfin montre sur son écran de connexion.
    #[serde(rename = "publicUsers", rename_all = "camelCase")]
    PublicUsers { base_url: String },
    /// Quick Connect est-il ouvert sur ce Jellyfin ?
    #[serde(rename = "quickConnectEnabled", rename_all = "camelCase")]
    QuickConnectEnabled { base_url: String },
    /// Une connexion ou une inscription refusée, en mots.
    #[serde(rename = "failureWords")]
    FailureWords { failure: Failure, place: Place },
}

/// Un serveur proposé à l'écran : connu de l'appareil, annoncé sur le réseau, ou les deux.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectServer")]
pub struct OfferedServer {
    pub server_id: String,
    pub name: Option<String>,
    /// L'adresse à employer : la dernière qui a marché, sinon celle annoncée.
    pub address: String,
    pub version: Option<String>,
    /// L'appareil le connaît déjà (mémoire des comptes).
    pub known: bool,
    /// Il vient de répondre sur le réseau local.
    pub on_network: bool,
    /// Les comptes que l'appareil y retient.
    pub accounts: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectServers")]
pub struct OfferedServers {
    pub servers: Vec<OfferedServer>,
    /// Faux : l'hôte n'a pas d'UDP (ou n'a pas pu diffuser) — seuls les connus sont là.
    pub network_searched: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum ConnectAnswer {
    #[serde(rename = "discover")]
    Discover(OfferedServers),
    #[serde(rename = "findServer")]
    FindServer(FoundServer),
    #[serde(rename = "identify")]
    Identify(Identified),
    #[serde(rename = "entry")]
    Entry(Entry),
    #[serde(rename = "publicUsers")]
    PublicUsers(Vec<PublicUser>),
    #[serde(rename = "quickConnectEnabled")]
    QuickConnectEnabled(bool),
    #[serde(rename = "failureWords")]
    FailureWords(FailureWords),
}

pub async fn handle(context: &CoreContext, intent: ConnectIntent) -> Result<ConnectAnswer, Refusal> {
    match intent {
        // Sans le direct (H-11) : aucun Jellyfin à proposer, et rien à chercher sur le réseau.
        ConnectIntent::Discover { .. } if !direct_gate::jellyfin_direct() => {
            Ok(ConnectAnswer::Discover(OfferedServers {
                servers: Vec::new(),
                network_searched: false,
            }))
        }
        ConnectIntent::Discover { listen_ms } => {
            network::offered(context, listen_ms).await.map(ConnectAnswer::Discover)
        }
        ConnectIntent::FindServer { address } => {
            direct_gate::require_jellyfin_direct()?;
            find::find_server(context, &address)
                .await
                .map(ConnectAnswer::FindServer)
        }
        ConnectIntent::Entry => entry::entry(context).await.map(ConnectAnswer::Entry),
        ConnectIntent::Identify { address } => identify::identify(context, &address).await.map(ConnectAnswer::Identify),
        ConnectIntent::PublicUsers { base_url } => {
            direct_gate::require_jellyfin_direct()?;
            public::public_users(context, &base_url)
                .await
                .map(ConnectAnswer::PublicUsers)
        }
        ConnectIntent::QuickConnectEnabled { base_url } => {
            direct_gate::require_jellyfin_direct()?;
            public::quick_connect_enabled(context, &base_url)
                .await
                .map(ConnectAnswer::QuickConnectEnabled)
        }
        ConnectIntent::FailureWords { failure, place } => {
            Ok(ConnectAnswer::FailureWords(words::failure_words(&failure, place)))
        }
    }
}

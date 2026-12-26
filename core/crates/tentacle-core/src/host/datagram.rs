//! Le service UDP de l'hôte — ce dont la DÉCOUVERTE d'un Jellyfin sur le
//! réseau local a besoin (`session::discovery` : « who is JellyfinServer? »
//! diffusé sur le port 7359, une réponse JSON par serveur).
//!
//! Le cœur ne choisit pas sa pile réseau : l'hôte natif (mobile, TV, bureau)
//! diffuse et écoute par ses sockets (`tentacle-core-native`, `datagram.rs`) ;
//! une page web n'a pas d'UDP (`None`, et la découverte le dit) ; un test pose
//! ses réponses (`testing::FakeDatagrams`).
//!
//! Rien de ce qui passe ici ne se journalise : une réponse porte des adresses.

use async_trait::async_trait;

use super::http::TransportError;

/// Une réponse reçue : l'adresse IP de qui l'a envoyée, et ses octets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Datagram {
    pub from: String,
    pub payload: Vec<u8>,
}

/// Diffuser un message sur le réseau local et recueillir les réponses.
#[async_trait(?Send)]
pub trait DatagramProbe {
    /// Envoie `payload` en DIFFUSION (255.255.255.255) sur le port `port`, puis
    /// écoute les réponses pendant `listen_ms`. Au plus `max_replies` réponses ;
    /// une réponse trop longue est ignorée. Aucune réponse n'est une liste vide,
    /// jamais une erreur ; une erreur dit que l'hôte n'a pas pu diffuser.
    async fn broadcast(
        &self,
        port: u16,
        payload: &[u8],
        listen_ms: u32,
        max_replies: usize,
    ) -> Result<Vec<Datagram>, TransportError>;

    /// La même question en diffusion ET, directement, à chaque adresse du
    /// sous-réseau de l'appareil (un /24 privé) : derrière un pont Docker, seule
    /// la question envoyée à la machine reçoit sa réponse (`session::rapid`,
    /// mesuré). Un hôte qui ne sait pas le faire s'en tient à la diffusion.
    async fn sweep(
        &self,
        port: u16,
        payload: &[u8],
        listen_ms: u32,
        max_replies: usize,
    ) -> Result<Vec<Datagram>, TransportError> {
        self.broadcast(port, payload, listen_ms, max_replies).await
    }

    /// L'adresse IPv4 de l'appareil sur sa route par défaut (« 192.168.1.23 »), lue sans rien émettre : elle dit
    /// sur QUEL réseau il est. `None` : pas de réseau, ou un hôte qui ne sait pas la lire.
    fn local_address(&self) -> Option<String> {
        None
    }
}

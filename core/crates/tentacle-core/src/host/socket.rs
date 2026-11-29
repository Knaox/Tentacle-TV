//! La SOCKET, vue du cœur : ouvrir, envoyer, recevoir, fermer — rien de la
//! pile dessous. Elle sert la socket Jellyfin du compte, SyncPlay et le canal
//! de session du serveur Tentacle.
//!
//! L'hôte natif la porte sur sa pile HTTP (mêmes certificats que ses
//! requêtes), la page et Node sur leur `WebSocket` ; un test la remplace par
//! une doublure qu'il pilote (`host::testing::FakeSockets`).
//!
//! ⚠️ Un jeton ne va JAMAIS dans `url` quand l'hôte sait poser des en-têtes
//! (`sends_headers`). Un navigateur ne le sait pas : c'est la seule situation
//! où un jeton voyage dans l'adresse d'une socket — et cette adresse ne se
//! journalise pas plus que le reste.

use std::rc::Rc;

use async_trait::async_trait;

/// De quoi ouvrir une socket.
#[derive(Clone, Debug)]
pub struct SocketRequest {
    /// `ws://…` ou `wss://…`.
    pub url: String,
    /// Les en-têtes de la poignée de main. Ignorés par un hôte qui ne sait
    /// pas les poser (`SocketConnector::sends_headers`).
    pub headers: Vec<(String, String)>,
    /// Les sous-protocoles demandés (`Sec-WebSocket-Protocol`).
    pub protocols: Vec<String>,
    /// Au-delà, l'ouverture est abandonnée (`SocketError::Timeout`).
    pub timeout_ms: u32,
}

impl SocketRequest {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            headers: Vec::new(),
            protocols: Vec::new(),
            timeout_ms: 15_000,
        }
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn timeout(mut self, timeout_ms: u32) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketMessage {
    Text(String),
    Binary(Vec<u8>),
}

impl SocketMessage {
    /// Le texte du message ; `None` pour un message binaire.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Binary(_) => None,
        }
    }
}

/// Où en est une socket. Elle naît ouverte : « en cours d'ouverture », c'est
/// le futur de `connect` qui n'a pas encore répondu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketState {
    Open,
    /// La fermeture est demandée, l'autre bout n'a pas encore répondu.
    Closing,
    Closed,
}

/// Qui a fermé la socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseCause {
    /// Nous (`Socket::close`).
    Local,
    /// L'autre bout, proprement — `code` dit pourquoi.
    Remote,
    /// La connexion est tombée sans fermeture (réseau, serveur arrêté).
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketClose {
    pub cause: CloseCause,
    /// Le code de fermeture, s'il y en a un (1000 normal ; 4xxx : ceux du serveur).
    pub code: Option<u16>,
}

/// Ce qui arrive d'une socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketEvent {
    Message(SocketMessage),
    /// La socket est finie. Rendu une fois, puis à chaque `receive` suivant.
    Closed(SocketClose),
}

/// Pourquoi une socket n'a pas pu s'ouvrir ou envoyer. Liste FERMÉE, sans
/// détail (un message de la pile peut porter une adresse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketError {
    /// Pas de réseau, nom introuvable, connexion refusée. C'est aussi tout ce
    /// qu'un navigateur dit d'une ouverture ratée.
    Unreachable,
    Timeout,
    /// Le certificat du serveur n'a pas été accepté.
    Tls,
    /// L'adresse est illisible, ou n'est pas celle d'une socket.
    InvalidRequest,
    /// Le serveur a répondu, mais pas par une socket : son statut HTTP
    /// (401 : jeton refusé). Les hôtes natifs seulement.
    Refused(u16),
    /// La socket est fermée : plus rien ne part.
    Closed,
    Other,
}

impl SocketError {
    /// Le code qui traverse la porte.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::Timeout => "timeout",
            Self::Tls => "tls",
            Self::InvalidRequest => "invalid_request",
            Self::Refused(401 | 403) => "socket_unauthorized",
            Self::Refused(_) => "socket_refused",
            Self::Closed => "socket_closed",
            Self::Other => "transport",
        }
    }
}

/// Ce que l'hôte prête pour les sockets : en ouvrir une.
#[async_trait(?Send)]
pub trait SocketConnector {
    /// Vrai si cet hôte pose les en-têtes de `SocketRequest` sur la poignée
    /// de main. Faux dans un navigateur, qui n'en laisse poser aucun : ce qui
    /// doit s'y dire passe alors par l'adresse ou par un premier message.
    fn sends_headers(&self) -> bool;

    /// Ouvre la socket ; elle est rendue OUVERTE, prête à envoyer.
    async fn connect(&self, request: SocketRequest) -> Result<Rc<dyn Socket>, SocketError>;
}

/// Une socket ouverte. La lâcher (dernier `Rc`) la ferme.
#[async_trait(?Send)]
pub trait Socket {
    fn state(&self) -> SocketState;

    /// Met `message` en file d'envoi et rend la main tout de suite.
    /// `Err(Closed)` si la socket n'est plus ouverte.
    fn send(&self, message: SocketMessage) -> Result<(), SocketError>;

    /// Ce qui arrive ensuite, dans l'ordre. UN seul lecteur à la fois.
    async fn receive(&self) -> SocketEvent;

    /// Demande la fermeture (1000 : normale). Sans effet si elle est déjà
    /// fermée ; `receive` rend ensuite `Closed`.
    fn close(&self, code: u16);
}

/// L'adresse de socket d'une adresse HTTP : `http` → `ws`, `https` → `wss`.
/// Une adresse déjà en `ws` est rendue telle quelle ; `None` pour le reste.
pub fn socket_url(http_url: &str) -> Option<String> {
    let (scheme, rest) = http_url.split_once("://")?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "http" | "ws" => "ws",
        "https" | "wss" => "wss",
        _ => return None,
    };
    Some(format!("{scheme}://{rest}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_http_address_becomes_a_socket_address() {
        assert_eq!(
            socket_url("https://jellyfin.test/base").as_deref(),
            Some("wss://jellyfin.test/base")
        );
        assert_eq!(
            socket_url("HTTP://10.0.0.2:8096").as_deref(),
            Some("ws://10.0.0.2:8096")
        );
        assert_eq!(socket_url("wss://déjà.test/x").as_deref(), Some("wss://déjà.test/x"));
        assert_eq!(socket_url("ftp://ailleurs.test"), None);
        assert_eq!(socket_url("sans schéma"), None);
    }

    #[test]
    fn a_refused_handshake_names_an_authorization_failure() {
        assert_eq!(SocketError::Refused(401).code(), "socket_unauthorized");
        assert_eq!(SocketError::Refused(502).code(), "socket_refused");
    }
}

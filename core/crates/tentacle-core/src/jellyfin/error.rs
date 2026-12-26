//! Pourquoi Jellyfin n'a pas répondu ce qu'on attendait — une liste FERMÉE.
//! Jamais un message brut : il peut porter une adresse ou un jeton.

use crate::door::Refusal;
use crate::host::TransportError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JellyfinError {
    /// La requête n'est pas arrivée (réseau, délai, certificat).
    Transport(TransportError),
    /// 401 : le jeton n'est pas, ou plus, accepté.
    Unauthorized,
    /// 403 : ce compte n'a pas ce droit.
    Forbidden,
    /// 404 : ce titre, ce compte ou cette route n'existe pas.
    NotFound,
    /// 502, 503, 504 après les reprises : le serveur redémarre ou est arrêté.
    Unavailable(u16),
    /// Tout autre statut d'échec.
    Status(u16),
    /// La réponse n'a pas la forme attendue.
    Unreadable,
    /// Aucune session : personne au nom de qui demander.
    NoSession,
}

impl JellyfinError {
    pub fn from_status(status: u16) -> Self {
        match status {
            401 => Self::Unauthorized,
            403 => Self::Forbidden,
            404 => Self::NotFound,
            502..=504 => Self::Unavailable(status),
            _ => Self::Status(status),
        }
    }

    /// Le statut HTTP, quand c'est le serveur qui a refusé.
    pub fn status(self) -> Option<u16> {
        match self {
            Self::Unauthorized => Some(401),
            Self::Forbidden => Some(403),
            Self::NotFound => Some(404),
            Self::Unavailable(status) | Self::Status(status) => Some(status),
            Self::Transport(_) | Self::Unreadable | Self::NoSession => None,
        }
    }

    /// Le code qui traverse la porte.
    pub fn code(self) -> &'static str {
        match self {
            Self::Transport(error) => error.code(),
            Self::Unauthorized => "jellyfin_unauthorized",
            Self::Forbidden => "jellyfin_forbidden",
            Self::NotFound => "jellyfin_not_found",
            Self::Unavailable(_) => "jellyfin_unavailable",
            Self::Status(429) => crate::net::REFUSAL_RATE_LIMITED,
            Self::Status(_) => "jellyfin_error",
            Self::Unreadable => "jellyfin_unreadable",
            Self::NoSession => "no_session",
        }
    }
}

/// Un domaine écrit `client.get(…).await?` dans un traitement qui rend `Refusal`.
impl From<JellyfinError> for Refusal {
    fn from(error: JellyfinError) -> Self {
        Self(error.code())
    }
}

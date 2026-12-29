//! Le CLIENT DU SERVEUR TENTACLE — ses routes `/api/*`, parlées EXACTEMENT
//! comme les clients d'aujourd'hui : `Authorization: Bearer <jeton>` (jeton
//! Jellyfin du compte, jeton d'appareil d'une TV, jeton d'une session de
//! profil), et pour le client web le cookie de session, qui part avec.
//!
//! Le contrat réseau du serveur est GELÉ : ni route, ni champ, ni en-tête ne
//! change ici.
//!
//! ```ignore
//! let server = context.tentacle()?;                       // refus `no_server` en direct
//! let config: Value = server.get("/api/config").await?;
//! let reply: Value = server.post("/api/pair/tv-token", &json!({})).await?;
//! ```

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, HttpRequest, HttpResponse, TransportError};
use crate::net::{RefusedResponse, Upstream, admitted, build_url, replays};

/// Comment joindre le serveur Tentacle, et au nom de qui.
#[derive(Clone, Debug)]
pub struct TentacleAccess {
    /// L'adresse du serveur, sans `/api`.
    pub server_url: String,
    /// Le jeton à présenter ; `None` pour le client web sans copie du jeton
    /// (son cookie suffit) et avant la connexion.
    pub token: Option<String>,
    /// Client web : joindre le cookie de session (`credentials: "include"`).
    pub with_credentials: bool,
}

/// Pourquoi le serveur Tentacle n'a pas répondu ce qu'on attendait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TentacleError {
    Transport(TransportError),
    /// 401 : le jeton n'est pas, ou plus, accepté.
    Unauthorized,
    /// 403 : refusé à ce compte (droits, compte bloqué).
    Forbidden,
    NotFound,
    /// 409, 422… : la demande est refusée telle quelle.
    Status(u16),
    /// 502, 503, 504 : le serveur redémarre, ou sa base migre.
    Unavailable(u16),
    Unreadable,
    NoSession,
    /// La session est en mode direct : il n'y a pas de serveur Tentacle.
    NoServer,
}

impl TentacleError {
    pub fn from_status(status: u16) -> Self {
        match status {
            401 => Self::Unauthorized,
            403 => Self::Forbidden,
            404 => Self::NotFound,
            502..=504 => Self::Unavailable(status),
            _ => Self::Status(status),
        }
    }

    pub fn status(self) -> Option<u16> {
        match self {
            Self::Unauthorized => Some(401),
            Self::Forbidden => Some(403),
            Self::NotFound => Some(404),
            Self::Status(status) | Self::Unavailable(status) => Some(status),
            _ => None,
        }
    }

    /// Le code qui traverse la porte.
    pub fn code(self) -> &'static str {
        match self {
            Self::Transport(error) => error.code(),
            Self::Unauthorized => "server_unauthorized",
            Self::Forbidden => "server_forbidden",
            Self::NotFound => "server_not_found",
            Self::Status(429) => crate::net::REFUSAL_RATE_LIMITED,
            Self::Status(_) => "server_error",
            Self::Unavailable(_) => "server_unavailable",
            Self::Unreadable => "server_unreadable",
            Self::NoSession => "no_session",
            Self::NoServer => "no_server",
        }
    }
}

impl From<TentacleError> for Refusal {
    fn from(error: TentacleError) -> Self {
        Self(error.code())
    }
}

#[derive(Clone)]
pub struct TentacleClient {
    context: CoreContext,
    access: TentacleAccess,
}

impl TentacleClient {
    pub fn new(context: &CoreContext, access: TentacleAccess) -> Self {
        Self {
            context: context.clone(),
            access,
        }
    }

    pub fn access(&self) -> &TentacleAccess {
        &self.access
    }

    /// Une requête prête à partir : adresse, jeton, cookies, langue.
    pub fn request(&self, method: HttpMethod, path: &str, query: &[(&str, &str)]) -> HttpRequest {
        let mut request = HttpRequest::new(method, build_url(&self.access.server_url, path, query))
            .credentials(self.access.with_credentials)
            .timeout(self.context.net.request_timeout_ms());
        if let Some(token) = &self.access.token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(language) = self.context.net.language() {
            request = request.header("Accept-Language", language);
        }
        request
    }

    /// Envoie UNE fois (les routes du serveur ne se rejouent pas d'elles-mêmes
    /// aujourd'hui) et rend la réponse de succès ; un refus est montré aux
    /// guets (`context.net.on_refused` : base en migration, compte bloqué).
    /// Par la mise en commun des lectures en vol (`net/coalesce.rs`), comme Jellyfin : deux vues
    /// qui lisent `home-layout` ensemble ne le font partir qu'une fois ; une écriture ouvre une
    /// nouvelle époque.
    pub async fn send(&self, request: HttpRequest, path: &str) -> Result<HttpResponse, TentacleError> {
        // Hors ligne (manuel, ou serveur confirmé injoignable) : rien ne part, le refus est immédiat
        // (contrat du hors ligne, vague 4I) — jamais un délai de 12 s sur un serveur qu'on sait muet.
        if crate::connectivity::offline_now(&self.context) {
            return Err(TentacleError::Transport(TransportError::Unreachable));
        }
        let mut response = self.send_admitted(request.clone()).await?;
        // La limite du serveur (429), et une attente courte : la demande repart une fois.
        if replays(&self.context, &response).await {
            response = self.send_admitted(request).await?;
        }
        if response.is_success() {
            return Ok(response);
        }
        self.context.net.report_refused(&RefusedResponse {
            upstream: Upstream::Tentacle,
            path,
            response: &response,
        });
        Err(TentacleError::from_status(response.status))
    }

    /// La même demande, et la réponse QUELLE QU'ELLE SOIT : pour une route dont le refus porte un corps à lire (pourquoi, et
    /// d'où repartir). `Err` : le serveur n'a pas répondu.
    pub async fn exchange(&self, request: HttpRequest, path: &str) -> Result<HttpResponse, TentacleError> {
        if crate::connectivity::offline_now(&self.context) {
            return Err(TentacleError::Transport(TransportError::Unreachable));
        }
        let response = self.send_admitted(request).await?;
        if !response.is_success() {
            self.context.net.report_refused(&RefusedResponse {
                upstream: Upstream::Tentacle,
                path,
                response: &response,
            });
        }
        Ok(response)
    }

    /// Un envoi, si le serveur n'a pas demandé d'attendre (`net/throttle.rs`).
    async fn send_admitted(&self, request: HttpRequest) -> Result<HttpResponse, TentacleError> {
        if let Some(refused) = admitted(&self.context).await {
            return Ok(refused);
        }
        let http = &self.context.host.http;
        let coalescer = self.context.net.coalescer();
        coalescer
            .send(request, |request| http.send(request))
            .await
            .map_err(|error| {
                self.context.net.report_suspect();
                TentacleError::Transport(error)
            })
    }

    /// `GET path`, lu en JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, TentacleError> {
        self.get_with(path, &[]).await
    }

    /// `GET path?query`, lu en JSON.
    pub async fn get_with<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, TentacleError> {
        let request = self.request(HttpMethod::Get, path, query);
        self.send(request, path).await?.json().ok_or(TentacleError::Unreadable)
    }

    /// `POST path` avec un corps JSON, réponse lue en JSON.
    pub async fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T, TentacleError> {
        let request = self.request(HttpMethod::Post, path, &[]).json(body);
        self.send(request, path).await?.json().ok_or(TentacleError::Unreadable)
    }

    /// Une écriture dont la réponse n'est pas lue (`PUT`, `PATCH`, `DELETE`, `POST`).
    pub async fn write(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> Result<(), TentacleError> {
        let mut request = self.request(method, path, &[]);
        if let Some(body) = body {
            request = request.json(body);
        }
        self.send(request, path).await.map(|_| ())
    }
}

#[cfg(test)]
#[path = "tentacle_tests.rs"]
mod tests;

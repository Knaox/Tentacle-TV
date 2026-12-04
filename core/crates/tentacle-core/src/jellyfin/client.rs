//! Le CLIENT JELLYFIN du cœur — une requête au nom de l'UTILISATEUR de la
//! session, jamais une clé d'administration.
//!
//! Deux routes, une seule forme pour les domaines :
//! - `Direct` : Jellyfin joint sans intermédiaire, en-tête
//!   `Authorization: MediaBrowser … Token="…"` — la seule authentification
//!   que Jellyfin 12 garde par défaut ;
//! - `TentacleProxy` : par le serveur Tentacle (`<serveur>/api/jellyfin`),
//!   en-têtes `X-Emby-Authorization` et `X-Emby-Token` — les seuls qu'un
//!   serveur Tentacle ancien lise ; un serveur à jour les traduit.
//!
//! Avec un serveur Tentacle, la route DIRECTE porte le relais en repli
//! (`with_relay`) : une panne de transport rend la main au relais, qui rejoue
//! la requête, et la route le sait (`session/route`).
//!
//! ⚠️ Le jeton ne va JAMAIS dans une adresse, et rien ici ne journalise.
//!
//! ```ignore
//! let jellyfin = context.session.jellyfin()?;
//! let user: Value = jellyfin.get("/Users/Me", &[]).await?;
//! let page: Items = jellyfin.get("/Items", &[("Limit", "20"), ("Recursive", "true")]).await?;
//! jellyfin.execute(JellyfinRequest::post("/Sessions/Playing").json(&report).telemetry()).await?;
//! ```

use std::rc::Rc;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::auth_watch::AuthWatch;
use super::error::JellyfinError;
use super::identity::{JellyfinIdentity, auth_header};
use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpRequest, HttpResponse, SocketRequest, TransportError, socket_url};
use crate::net::{RefusedResponse, RetryPlan, Upstream, build_url, send_with_plan};

/// Les en-têtes du proxy Tentacle (`JELLYFIN_AUTH_HEADER`, `JELLYFIN_TOKEN_HEADER`).
const PROXY_AUTH_HEADER: &str = "X-Emby-Authorization";
const PROXY_TOKEN_HEADER: &str = "X-Emby-Token";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JellyfinRoute {
    Direct,
    TentacleProxy,
}

/// Comment joindre Jellyfin, et au nom de qui.
#[derive(Clone, Debug)]
pub struct JellyfinAccess {
    /// L'adresse de Jellyfin, ou celle du proxy (`<serveur>/api/jellyfin`).
    pub base_url: String,
    pub route: JellyfinRoute,
    pub identity: JellyfinIdentity,
    /// Le jeton de l'utilisateur ; `None` avant la connexion.
    pub token: Option<String>,
    /// Client web : la session vit aussi dans un cookie, qui part avec.
    pub with_credentials: bool,
}

/// Une requête à Jellyfin : un chemin, des paramètres, parfois un corps.
#[derive(Clone, Debug)]
pub struct JellyfinRequest {
    pub(crate) method: HttpMethod,
    pub(crate) path: String,
    pub(crate) query: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    /// Le type du corps quand il n'est pas du JSON (une image envoyée : C-29).
    content_type: Option<&'static str>,
    counts_for_expiry: bool,
}

impl JellyfinRequest {
    pub fn new(method: HttpMethod, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            query: Vec::new(),
            body: None,
            content_type: None,
            counts_for_expiry: true,
        }
    }

    pub fn get(path: impl Into<String>) -> Self {
        Self::new(HttpMethod::Get, path)
    }

    pub fn post(path: impl Into<String>) -> Self {
        Self::new(HttpMethod::Post, path)
    }

    pub fn delete(path: impl Into<String>) -> Self {
        Self::new(HttpMethod::Delete, path)
    }

    /// Ajoute un paramètre (encodé à l'envoi). ⚠️ Jamais un jeton.
    pub fn query(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.push((name.into(), value.into()));
        self
    }

    /// Le corps, en JSON — les entiers écrits comme `JSON.stringify` (`js_body`).
    pub fn json(mut self, body: &impl Serialize) -> Self {
        self.body = super::js_body::js_json_body(body);
        self
    }

    /// Un corps BRUT et son type (Jellyfin lit le format d'une image dans `Content-Type`).
    pub fn raw(mut self, body: Vec<u8>, content_type: &'static str) -> Self {
        self.body = Some(body);
        self.content_type = Some(content_type);
        self
    }

    /// Un envoi de télémétrie (rapport de lecture) : son 401 ne compte pas
    /// vers la fin de session et ne déconnecte personne (`noAuthExpiry`).
    pub fn telemetry(mut self) -> Self {
        self.counts_for_expiry = false;
        self
    }
}

#[derive(Clone)]
pub struct JellyfinClient {
    context: CoreContext,
    access: Rc<JellyfinAccess>,
    watch: AuthWatch,
    /// Le relais du serveur derrière une route directe (session avec serveur).
    relay: Option<Rc<JellyfinAccess>>,
}

/// Une panne de transport après laquelle la requête peut repartir par le
/// relais : toute lecture ; une écriture seulement si elle n'a pas pu
/// arriver (jamais un doublon sur un délai dépassé).
fn replayable(method: HttpMethod, error: TransportError) -> bool {
    method.is_read() || matches!(error, TransportError::Unreachable | TransportError::Tls)
}

impl JellyfinClient {
    pub fn new(context: &CoreContext, access: JellyfinAccess, watch: AuthWatch) -> Self {
        Self {
            context: context.clone(),
            access: Rc::new(access),
            watch,
            relay: None,
        }
    }

    /// Le relais du serveur Tentacle, en repli d'une route directe.
    pub fn with_relay(mut self, relay: JellyfinAccess) -> Self {
        self.relay = Some(Rc::new(relay));
        self
    }

    /// Vrai quand ce client parle à Jellyfin en direct ALORS qu'un serveur
    /// Tentacle est là (il garde le relais en repli).
    pub fn beside_server(&self) -> bool {
        self.relay.is_some()
    }

    pub fn access(&self) -> &JellyfinAccess {
        &self.access
    }

    /// L'adresse d'un chemin de Jellyfin — SANS jeton (images, liens) ; une image gardée hors ligne : `file://`.
    pub fn url<K: AsRef<str>, V: AsRef<str>>(&self, path: &str, query: &[(K, V)]) -> String {
        if let Some(local) = crate::offline::local_server::offline_image_url(&self.context, path) {
            return local;
        }
        build_url(&self.access.base_url, path, query)
    }

    /// Envoie la requête et rend la réponse de succès ; HORS LIGNE, rien ne part (« Jellyfin local », 4I).
    pub async fn send(&self, request: JellyfinRequest) -> Result<HttpResponse, JellyfinError> {
        if crate::connectivity::offline_now(&self.context) {
            return crate::offline::local_server::serve_jellyfin(&self.context, &request);
        }
        let Some(relay) = &self.relay else {
            return self.send_on(&self.access, request, RetryPlan::FULL).await;
        };
        match self
            .send_on(&self.access, request.clone(), RetryPlan::first_leg())
            .await
        {
            Err(JellyfinError::Transport(error)) => {
                crate::session::route::direct_failed(&self.context);
                if !replayable(request.method, error) {
                    return Err(JellyfinError::Transport(error));
                }
                self.send_on(relay, request, RetryPlan::FULL).await
            }
            answer => answer,
        }
    }

    pub(crate) async fn send_on(
        &self,
        access: &JellyfinAccess,
        request: JellyfinRequest,
        plan: RetryPlan,
    ) -> Result<HttpResponse, JellyfinError> {
        let token = access.token.as_deref();
        let identity = auth_header(&access.identity, token);
        let mut http = HttpRequest::new(
            request.method,
            build_url(&access.base_url, &request.path, &request.query),
        )
        .header("Content-Type", request.content_type.unwrap_or("application/json"))
        .credentials(access.with_credentials);
        http = match access.route {
            JellyfinRoute::Direct => http.header("Authorization", identity),
            JellyfinRoute::TentacleProxy => {
                let http = http.header(PROXY_AUTH_HEADER, identity);
                match token {
                    Some(token) => http.header(PROXY_TOKEN_HEADER, token),
                    None => http,
                }
            }
        };
        if let Some(language) = self.context.net.language() {
            http = http.header("Accept-Language", language);
        }
        http.body = request.body;

        let upstream = match access.route {
            JellyfinRoute::Direct => Upstream::Jellyfin,
            JellyfinRoute::TentacleProxy => Upstream::Tentacle,
        };
        let response = send_with_plan(&self.context, http, upstream, &request.path, plan)
            .await
            .map_err(JellyfinError::Transport)?;
        if response.is_success() {
            self.watch.accepted();
            return Ok(response);
        }
        if response.status == 401 && token.is_some() && request.counts_for_expiry {
            self.watch.unauthorized();
        }
        // Un refus du serveur Tentacle (compte bloqué, connexion refusée) :
        // montré aux guets. Les 502–504 l'ont déjà été par l'échelle.
        if upstream == Upstream::Tentacle && !matches!(response.status, 502..=504) {
            self.context.net.report_refused(&RefusedResponse {
                upstream,
                path: &request.path,
                response: &response,
            });
        }
        Err(JellyfinError::from_status(response.status))
    }

    /// Envoie et lit la réponse en JSON.
    pub async fn fetch<T: DeserializeOwned>(&self, request: JellyfinRequest) -> Result<T, JellyfinError> {
        self.send(request).await?.json().ok_or(JellyfinError::Unreadable)
    }

    /// Envoie sans rien attendre en retour (204, corps ignoré).
    pub async fn execute(&self, request: JellyfinRequest) -> Result<(), JellyfinError> {
        self.send(request).await.map(|_| ())
    }

    /// `GET path?query`, lu en JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, JellyfinError> {
        let mut request = JellyfinRequest::get(path);
        for (name, value) in query {
            request = request.query(*name, *value);
        }
        self.fetch(request).await
    }

    /// `POST path` avec un corps JSON, réponse lue en JSON.
    pub async fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T, JellyfinError> {
        self.fetch(JellyfinRequest::post(path).json(body)).await
    }

    /// De quoi ouvrir la socket de Jellyfin (`/socket`) au nom de ce compte :
    /// `LibraryChanged`, `UserDataChanged`, SyncPlay. `None` par le proxy
    /// (c'est alors le serveur Tentacle qui la tient) ou sans jeton.
    ///
    /// Le jeton va dans l'en-tête de la poignée de main. Un navigateur n'en
    /// pose aucun : là, et là seulement, il part dans l'adresse (`ApiKey`).
    /// Avec un serveur Tentacle (`beside_server`) : jamais — son canal de
    /// session tient déjà la socket du compte et en relaie les évènements.
    pub fn socket_request(&self) -> Option<SocketRequest> {
        let access = &self.access;
        if access.route != JellyfinRoute::Direct || self.relay.is_some() {
            return None;
        }
        let token = access.token.as_deref()?;
        let base = socket_url(crate::net::normalize_base_url(&access.base_url))?;
        if self.context.host.sockets.sends_headers() {
            let none: [(&str, &str); 0] = [];
            return Some(
                SocketRequest::new(build_url(&base, "/socket", &none))
                    .header("Authorization", auth_header(&access.identity, Some(token))),
            );
        }
        let query = [("ApiKey", token), ("deviceId", access.identity.device_id.as_str())];
        Some(SocketRequest::new(build_url(&base, "/socket", &query)))
    }
}

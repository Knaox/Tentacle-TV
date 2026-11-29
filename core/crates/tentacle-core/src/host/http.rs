//! Le réseau, vu du cœur : une requête, une réponse, rien de la pile dessous.

use async_trait::async_trait;
use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }

    /// Vrai pour ce qui ne fait que lire : seules ces requêtes se rejouent
    /// sans risque de doublon.
    pub fn is_read(self) -> bool {
        matches!(self, Self::Get | Self::Head)
    }
}

/// Une requête. ⚠️ Un jeton ne va JAMAIS dans `url` : il va dans `headers`,
/// que personne ne journalise.
#[derive(Clone, Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// Au-delà, l'hôte abandonne et rend `TransportError::Timeout`.
    pub timeout_ms: u32,
    /// Joindre les cookies de la page (`credentials: "include"`) : la session
    /// du client web vit dans un cookie que JavaScript ne lit pas. Sans effet
    /// hors d'un navigateur — un hôte natif ne garde aucun cookie.
    pub with_credentials: bool,
    /// Suivre les redirections (vrai par défaut). Faux : la réponse 3xx
    /// revient TELLE QUELLE (`Location` dans ses en-têtes) et c'est l'appelant
    /// qui décide d'aller plus loin, en revalidant chaque adresse — les
    /// requêtes déléguées d'une extension ne rendent jamais la réponse d'un
    /// hôte non déclaré. ⚠️ Sur le web, `fetch` ne montre pas une redirection
    /// refusée : statut 0, aucun en-tête (« opaqueredirect ») — l'adresse
    /// suivante n'y est pas lisible, la redirection vaut un refus.
    pub follow_redirects: bool,
    /// Une borne propre à CETTE requête (octets du corps de la réponse) : l'hôte
    /// cesse de lire dès qu'elle est dépassée et rend `TransportError::TooLarge`,
    /// sans attendre la borne générale du transport. `None` : la borne générale
    /// seule. Les requêtes déléguées d'une extension la posent (S-16) : une
    /// réponse hostile n'est jamais lue en entier avant d'être refusée. Tenue par
    /// l'hôte natif ; un navigateur rend le corps d'un bloc (`fetch`) et ne la
    /// tient pas — l'appelant recompte toujours ce qu'il a reçu.
    pub max_response_bytes: Option<usize>,
}

impl HttpRequest {
    pub fn new(method: HttpMethod, url: impl Into<String>) -> Self {
        Self {
            method,
            url: url.into(),
            headers: Vec::new(),
            body: None,
            timeout_ms: 15_000,
            with_credentials: false,
            follow_redirects: true,
            max_response_bytes: None,
        }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new(HttpMethod::Get, url)
    }

    pub fn post(url: impl Into<String>) -> Self {
        Self::new(HttpMethod::Post, url)
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn timeout(mut self, timeout_ms: u32) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    pub fn credentials(mut self, with_credentials: bool) -> Self {
        self.with_credentials = with_credentials;
        self
    }

    /// `false` : ne pas suivre les redirections (`follow_redirects`).
    pub fn redirects(mut self, follow: bool) -> Self {
        self.follow_redirects = follow;
        self
    }

    /// La borne du corps de la réponse pour cette requête (`max_response_bytes`).
    pub fn max_response(mut self, bytes: usize) -> Self {
        self.max_response_bytes = Some(bytes);
        self
    }

    /// Le corps, en JSON, avec son `Content-Type`. Une valeur qui ne se
    /// sérialise pas (jamais vu pour nos types) laisse la requête sans corps.
    pub fn json(mut self, body: &impl Serialize) -> Self {
        if let Ok(bytes) = serde_json::to_vec(body) {
            self.body = Some(bytes);
            self.headers
                .push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        self
    }

    /// La valeur d'un en-tête de la requête (nom sans égard à la casse).
    pub fn header_value(&self, name: &str) -> Option<&str> {
        find_header(&self.headers, name)
    }
}

#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// La valeur d'un en-tête de la réponse (nom sans égard à la casse).
    pub fn header(&self, name: &str) -> Option<&str> {
        find_header(&self.headers, name)
    }

    /// Le corps lu comme du JSON ; `None` s'il n'en est pas, ou pas de cette forme.
    pub fn json<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_slice(&self.body).ok()
    }
}

fn find_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

/// Pourquoi une requête n'a pas eu de réponse. Liste FERMÉE et sans détail :
/// un message de la pile réseau peut porter une adresse ou un jeton, il ne
/// remonte jamais jusqu'à un client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportError {
    /// Pas de réseau, nom introuvable, connexion refusée.
    Unreachable,
    /// Rien dans le délai.
    Timeout,
    /// Le certificat du serveur n'a pas été accepté.
    Tls,
    /// La requête elle-même est mal formée (adresse illisible).
    InvalidRequest,
    /// Tout le reste.
    Other,
    /// La réponse dépasse la borne que la requête s'était donnée (`max_response_bytes`).
    TooLarge,
}

impl TransportError {
    /// Le code qui traverse la porte.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::Timeout => "timeout",
            Self::Tls => "tls",
            Self::InvalidRequest => "invalid_request",
            Self::Other => "transport",
            Self::TooLarge => "too_large",
        }
    }
}

/// La pile réseau de l'hôte.
#[async_trait(?Send)]
pub trait HttpTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError>;
}

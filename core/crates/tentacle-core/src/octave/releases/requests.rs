//! Les routes `releases` de l'extension de musique, relayées par le serveur Tentacle (`releaseRequests.ts`). Un refus rend
//! son code, jamais un message.

use serde_json::{Value, json};

use super::model::{LocalFile, read_refusal};
use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpRequest};
use crate::octave::extension::MusicProvider;
use crate::octave::mode::paths::encode_uri_component;

/// Un morceau de deux mégaoctets passe en deux minutes sur un réseau très lent.
const CHUNK_TIMEOUT_MS: u32 = 120_000;

/// Pourquoi un appel n'a pas abouti.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Failure {
    pub refusal: String,
    /// Le réseau, une panne : l'essai se refait.
    pub transient: bool,
    /// Un morceau envoyé à la mauvaise place : ce que le serveur tient déjà.
    pub received: Option<u64>,
}

impl Failure {
    pub fn of(refusal: &str, transient: bool) -> Self {
        Self {
            refusal: refusal.to_owned(),
            transient,
            received: None,
        }
    }
}

/// Ce que dit une réponse refusée. PUR.
pub(super) fn failure_of(status: u16, body: Option<&Value>) -> Failure {
    let transient = status == 429 || status >= 500;
    let received = body.and_then(|body| body["received"].as_u64());
    if status == 409 && received.is_some() {
        return Failure {
            received,
            ..Failure::of("failed", true)
        };
    }
    if let Some(error) = body.and_then(|body| body.get("error")) {
        return Failure::of(&read_refusal(Some(error)), transient);
    }
    match status {
        413 => Failure::of("tooLarge", false),
        404 => Failure::of("notFound", false),
        403 => Failure::of("forbidden", false),
        _ => Failure::of("failed", transient),
    }
}

/// Les routes d'une extension.
#[derive(Clone)]
pub(super) struct Routes {
    context: CoreContext,
    base: String,
}

impl Routes {
    pub fn of(context: &CoreContext, provider: &MusicProvider) -> Option<Self> {
        Some(Self {
            context: context.clone(),
            base: provider.route("releases")?,
        })
    }

    async fn call(
        &self,
        method: HttpMethod,
        tail: &str,
        query: &[(&str, &str)],
        prepare: impl FnOnce(HttpRequest) -> HttpRequest,
    ) -> Result<Value, Failure> {
        let client = self.context.tentacle().map_err(|_| Failure::of("failed", false))?;
        let path = format!("{}{tail}", self.base);
        let request = prepare(client.request(method, &path, query));
        // Le corps d'un refus porte son code : la réponse se lit quel que soit son statut.
        let answer = client.exchange(request, &path).await;
        let answer = answer.map_err(|_| Failure::of("failed", true))?;
        let body = answer.json::<Value>();
        if answer.is_success() {
            return Ok(body.unwrap_or(Value::Null));
        }
        Err(failure_of(answer.status, body.as_ref()))
    }

    pub async fn start_link(&self, url: &str) -> Result<Value, Failure> {
        let body = json!({ "url": url });
        self.call(HttpMethod::Post, "/link", &[], |request| request.json(&body))
            .await
    }

    pub async fn start_files(&self, files: &[LocalFile], album_hint: Option<&str>) -> Result<Value, Failure> {
        let one = |file: &LocalFile| json!({ "name": file.name, "size": file.size, "type": file.mime });
        let mut body = json!({ "files": files.iter().map(one).collect::<Vec<_>>() });
        if let Some(hint) = album_hint {
            body["albumHint"] = json!(hint);
        }
        self.call(HttpMethod::Post, "/files", &[], |request| request.json(&body))
            .await
    }

    /// Un morceau, à sa place ; le dernier rend l'import à jour (`done: true`).
    pub async fn put_chunk(&self, upload: &str, offset: u64, bytes: Vec<u8>) -> Result<Value, Failure> {
        let tail = format!("/files/{}", encode_uri_component(upload));
        let offset = offset.to_string();
        let query = [("offset", offset.as_str())];
        self.call(HttpMethod::Put, &tail, &query, |request| {
            let mut request = request
                .header("Content-Type", "application/octet-stream")
                .timeout(CHUNK_TIMEOUT_MS);
            request.body = Some(bytes);
            request
        })
        .await
    }

    /// Ce que le serveur a déjà reçu d'un fichier.
    pub async fn uploaded(&self, upload: &str) -> Result<Value, Failure> {
        let tail = format!("/files/{}", encode_uri_component(upload));
        self.call(HttpMethod::Get, &tail, &[], |request| request).await
    }

    pub async fn job(&self, id: &str) -> Result<Value, Failure> {
        let tail = format!("/jobs/{}", encode_uri_component(id));
        self.call(HttpMethod::Get, &tail, &[], |request| request).await
    }

    pub async fn cancel(&self, id: &str) {
        let tail = format!("/jobs/{}", encode_uri_component(id));
        let _ = self.call(HttpMethod::Delete, &tail, &[], |request| request).await;
    }

    /// Les sorties importées par ce compte.
    pub async fn list(&self) -> Result<Value, Failure> {
        self.call(HttpMethod::Get, "", &[], |request| request).await
    }
}

//! L'EXÉCUTION d'une requête déléguée, depuis la connexion de l'appareil —
//! le port de `mobileClientFetch.ts` et de `client_fetch_run.cpp` (coquille) :
//!
//! - jugée ICI une seconde fois contre le manifeste lu par le cœur lui-même ;
//! - sans cookie ni aucun en-tête de Tentacle : seulement ceux de l'extension ;
//! - un délai UNIQUE sur tout le trajet ; corps refusé au-delà de `maxBytes` — la borne est
//!   donnée à CHAQUE requête (`HttpRequest::max_response`) : l'hôte cesse de lire dès qu'elle
//!   est dépassée (S-16), et le corps est recompté ici pour un hôte qui ne la tiendrait pas ;
//! - les redirections suivies PAR LE CŒUR (l'hôte ne les suit pas :
//!   `HttpRequest::redirects(false)`), trois au plus, chaque adresse revalidée
//!   contre les hôtes déclarés : hors d'eux, `refused`, rien n'est rendu.

use serde_json::{Value, json};
use url::Url;

use super::policy::{ClientFetchManifest, ClientFetchRequest, MAX_REDIRECTS, allowed_url};
use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpRequest, TransportError};

/// Le refus, dans la liste FERMÉE du contrat (`ClientFetchRefusal`).
pub fn refused(reason: &str) -> Value {
    json!({ "ok": false, "reason": reason })
}

/// La redirection suivante, revalidée ; `None` : on s'arrête (hors des hôtes, adresse illisible).
fn next_hop(from: &str, location: Option<&str>, hosts: &[String]) -> Option<Url> {
    let base = Url::parse(from).ok()?;
    let target = base.join(location?).ok()?;
    allowed_url(target.as_str(), hosts)
}

pub async fn run(context: &CoreContext, request: &ClientFetchRequest, manifest: &ClientFetchManifest) -> Value {
    let deadline = context.now_ms() + i64::from(request.timeout_ms);
    let (mut url, mut post, mut body) = (request.url.clone(), request.post, request.body.clone());
    for _ in 0..=MAX_REDIRECTS {
        let left = deadline - context.now_ms();
        if left <= 0 {
            return refused("timeout");
        }
        let method = if post { HttpMethod::Post } else { HttpMethod::Get };
        let mut http = HttpRequest::new(method, url.clone())
            .redirects(false)
            .max_response(request.max_bytes);
        http.timeout_ms = u32::try_from(left).unwrap_or(u32::MAX);
        for (name, value) in &request.headers {
            http = http.header(name, value);
        }
        if let Some(body) = &body {
            http.body = Some(body.clone().into_bytes());
        }
        let response = match context.host.http.send(http).await {
            Ok(response) => response,
            Err(TransportError::Timeout) => return refused("timeout"),
            Err(TransportError::TooLarge) => return refused("tooLarge"),
            Err(_) => return refused("network"),
        };
        if (300..400).contains(&response.status) {
            let Some(next) = next_hop(&url, response.header("location"), &manifest.hosts) else {
                return refused("refused");
            };
            // `fetch` : 303, et 301/302 d'un POST, repartent en GET sans corps ; 307/308 gardent tout.
            if response.status == 303 || (post && matches!(response.status, 301 | 302)) {
                (post, body) = (false, None);
            }
            url = next.to_string();
            continue;
        }
        // Un statut 0 (redirection opaque d'un navigateur) : rien de lisible, c'est un refus.
        if response.status == 0 {
            return refused("refused");
        }
        if response.body.len() > request.max_bytes {
            return refused("tooLarge");
        }
        let mut headers = serde_json::Map::new();
        if let Some(kind) = response.header("content-type") {
            headers.insert("content-type".to_owned(), Value::from(kind));
        }
        return json!({ "ok": true, "response": {
            "status": response.status,
            "url": url,
            "headers": headers,
            "body": String::from_utf8_lossy(&response.body),
        } });
    }
    refused("refused")
}

//! Un RÉSEAU de doublure : il rend les réponses qu'on lui a posées et retient
//! tout ce qu'on lui a demandé. Aucun test du cœur ne touche au vrai réseau.

use std::cell::RefCell;
use std::collections::VecDeque;

use async_trait::async_trait;

use crate::host::{HttpMethod, HttpRequest, HttpResponse, HttpTransport, TransportError};

pub type FakeAnswer = Result<HttpResponse, TransportError>;
type Handler = Box<dyn Fn(&HttpRequest) -> Option<FakeAnswer>>;

/// Les réponses posées pour une route : servies dans l'ordre, la DERNIÈRE
/// reste (une seule réponse sert toutes les demandes ; `[503, 503, 200]`
/// sert une échelle de reprises). Une réponse posée APRÈS que la dernière a
/// servi la remplace : le serveur a changé d'avis.
struct Route {
    method: HttpMethod,
    path: String,
    answers: VecDeque<FakeAnswer>,
    /// La réponse restée seule a déjà servi.
    stale: bool,
}

#[derive(Default)]
pub struct FakeHttp {
    routes: RefCell<Vec<Route>>,
    handlers: RefCell<Vec<Handler>>,
    requests: RefCell<Vec<HttpRequest>>,
    /// Un aller-retour SIMULÉ (temps de l'essai) : sans lui, chaque réponse arrive dans le même
    /// tour, et deux lectures ne sont jamais en vol ensemble.
    latency: RefCell<Option<(super::FakeTime, u64)>>,
}

impl FakeHttp {
    /// Chaque réponse arrive `ms` après le départ de sa requête, en temps d'essai (`time`).
    pub fn latency(&self, time: &super::FakeTime, ms: u64) {
        *self.latency.borrow_mut() = Some((time.clone(), ms));
    }

    /// Pose une réponse pour `method` + `path`. `path` est ce qui suit l'hôte
    /// dans l'adresse (`/System/Info/Public`) ; sans `?`, la requête est
    /// reconnue quels que soient ses paramètres.
    pub fn answer(&self, method: HttpMethod, path: &str, answer: FakeAnswer) {
        let mut routes = self.routes.borrow_mut();
        match routes
            .iter_mut()
            .find(|route| route.method == method && route.path == path)
        {
            Some(route) => {
                if route.stale {
                    route.answers.clear();
                    route.stale = false;
                }
                route.answers.push_back(answer);
            }
            None => routes.push(Route {
                method,
                path: path.to_owned(),
                answers: VecDeque::from([answer]),
                stale: false,
            }),
        }
    }

    /// Pose une réponse JSON.
    pub fn json(&self, method: HttpMethod, path: &str, status: u16, body: &str) {
        self.answer(method, path, Ok(json_response(status, body)));
    }

    /// Pose une réponse de RÉFÉRENCE (`core/contract/<file>`) : ce qu'un vrai
    /// serveur répond, rejoué hors ligne. Voir `core/contract/README.md`.
    pub fn replay(&self, file: &str) {
        self.replay_under("", file);
    }

    /// La même, sous un préfixe de chemin : `/api/jellyfin` pour ce que le
    /// proxy du serveur Tentacle relaie.
    pub fn replay_under(&self, prefix: &str, file: &str) {
        let recorded = Recorded::load(file);
        let method = match recorded.method.as_str() {
            "GET" => HttpMethod::Get,
            "HEAD" => HttpMethod::Head,
            "POST" => HttpMethod::Post,
            "PUT" => HttpMethod::Put,
            "PATCH" => HttpMethod::Patch,
            "DELETE" => HttpMethod::Delete,
            other => panic!("méthode inconnue dans {file} : {other}"),
        };
        let body = match (recorded.body, recorded.body_text) {
            (Some(body), _) => body.to_string(),
            (None, Some(text)) => text,
            (None, None) => String::new(),
        };
        self.answer(
            method,
            &format!("{prefix}{}", recorded.path),
            Ok(json_response(recorded.status, &body)),
        );
    }

    /// Pose une panne de réseau.
    pub fn fail(&self, method: HttpMethod, path: &str, error: TransportError) {
        self.answer(method, path, Err(error));
    }

    /// Une règle libre, essayée AVANT les routes : rend `None` pour laisser
    /// passer. De quoi répondre d'après le corps ou les en-têtes.
    pub fn handle(&self, handler: impl Fn(&HttpRequest) -> Option<FakeAnswer> + 'static) {
        self.handlers.borrow_mut().push(Box::new(handler));
    }

    /// Tout ce qui a été demandé, dans l'ordre.
    pub fn requests(&self) -> Vec<HttpRequest> {
        self.requests.borrow().clone()
    }

    /// Les adresses demandées, dans l'ordre.
    pub fn urls(&self) -> Vec<String> {
        self.requests
            .borrow()
            .iter()
            .map(|request| request.url.clone())
            .collect()
    }

    pub fn last(&self) -> Option<HttpRequest> {
        self.requests.borrow().last().cloned()
    }

    /// Combien de fois `method` + `path` a été demandé.
    pub fn count(&self, method: HttpMethod, path: &str) -> usize {
        self.requests
            .borrow()
            .iter()
            .filter(|request| request.method == method && matches(&request.url, path))
            .count()
    }

    fn respond(&self, request: &HttpRequest) -> FakeAnswer {
        for handler in self.handlers.borrow().iter() {
            if let Some(answer) = handler(request) {
                return answer;
            }
        }
        let mut routes = self.routes.borrow_mut();
        let Some(route) = routes
            .iter_mut()
            .find(|route| route.method == request.method && matches(&request.url, &route.path))
        else {
            // Rien de posé : comme un serveur absent.
            return Err(TransportError::Unreachable);
        };
        if route.answers.len() > 1 {
            route.answers.pop_front().unwrap_or(Err(TransportError::Other))
        } else {
            route.stale = true;
            route.answers.front().cloned().unwrap_or(Err(TransportError::Other))
        }
    }
}

#[async_trait(?Send)]
impl HttpTransport for FakeHttp {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let latency = self.latency.borrow().clone();
        let Some((time, ms)) = latency else {
            let answer = self.respond(&request);
            self.requests.borrow_mut().push(request);
            return answer;
        };
        // La requête est PARTIE (comptée) ; sa réponse arrive après l'aller-retour.
        self.requests.borrow_mut().push(request.clone());
        crate::host::Sleeper::sleep(&time, ms).await;
        self.respond(&request)
    }
}

/// Un échange de référence, tel que `core/contract/` le range.
#[derive(serde::Deserialize)]
struct Recorded {
    method: String,
    path: String,
    status: u16,
    body: Option<serde_json::Value>,
    #[serde(rename = "bodyText")]
    body_text: Option<String>,
}

impl Recorded {
    fn load(file: &str) -> Self {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../contract")
            .join(file);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("réponse de référence illisible ({}) : {error}", path.display()));
        serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("réponse de référence mal formée ({}) : {error}", path.display()))
    }
}

/// Une réponse JSON toute faite.
pub fn json_response(status: u16, body: &str) -> HttpResponse {
    HttpResponse {
        status,
        headers: vec![("content-type".to_owned(), "application/json".to_owned())],
        body: body.as_bytes().to_vec(),
    }
}

/// Ce qui suit l'hôte dans une adresse : `/chemin?paramètres`.
pub fn path_and_query(url: &str) -> &str {
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    after_scheme.find('/').map_or("/", |start| &after_scheme[start..])
}

fn matches(url: &str, path: &str) -> bool {
    let asked = path_and_query(url);
    if path.contains('?') {
        asked == path
    } else {
        asked.split('?').next() == Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

    #[test]
    fn answers_are_served_in_order_and_the_last_one_stays() {
        let host = TestHost::new();
        host.http.json(HttpMethod::Get, "/ping", 503, "{}");
        host.http.json(HttpMethod::Get, "/ping", 200, r#"{"ok":true}"#);
        let http = host.http.clone();
        let statuses = host.block_on(async move {
            let mut statuses = Vec::new();
            for _ in 0..3 {
                let response = http.send(HttpRequest::get("http://serveur.test/ping?x=1")).await;
                statuses.push(response.map(|response| response.status));
            }
            statuses.push(
                http.send(HttpRequest::post("http://serveur.test/ping"))
                    .await
                    .map(|r| r.status),
            );
            statuses
        });
        assert_eq!(
            statuses,
            vec![Ok(503), Ok(200), Ok(200), Err(TransportError::Unreachable)]
        );
        assert_eq!(host.http.count(HttpMethod::Get, "/ping"), 3);
    }

    #[test]
    fn an_answer_posed_after_the_last_one_served_replaces_it() {
        let host = TestHost::new();
        let http = host.http.clone();
        let status = |host: &TestHost| {
            host.block_on(http.send(HttpRequest::get("http://serveur.test/etat")))
                .map(|response| response.status)
        };
        host.http.fail(HttpMethod::Get, "/etat", TransportError::Timeout);
        assert_eq!(status(&host), Err(TransportError::Timeout));
        host.http.json(HttpMethod::Get, "/etat", 200, "{}");
        assert_eq!(status(&host), Ok(200), "le serveur est revenu");
        assert_eq!(status(&host), Ok(200));
    }

    #[test]
    fn a_path_with_a_query_must_match_exactly() {
        assert!(matches("https://h.test/base/Items?Limit=2", "/base/Items"));
        assert!(matches("https://h.test/base/Items?Limit=2", "/base/Items?Limit=2"));
        assert!(!matches("https://h.test/base/Items?Limit=3", "/base/Items?Limit=2"));
        assert!(!matches("https://h.test/base/Items", "/Items"));
        assert_eq!(path_and_query("http://h.test"), "/");
    }
}

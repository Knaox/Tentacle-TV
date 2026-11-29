//! Les tests par la porte qui parlent au RÉSEAU : une session ouverte dans
//! chacun des deux modes, un Jellyfin de doublure, et le relevé de ce qui lui
//! a été demandé — méthode, chemin, corps, à l'octet.

use serde_json::{Value, json};

use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TEST_TOKEN, TestHost, path_and_query};
use crate::host::{HttpMethod, HttpRequest, TransportError};

/// Un cœur où une session est ouverte, et la route de Jellyfin dans ce mode.
pub struct Mode {
    pub host: TestHost,
    /// « direct » ou « serveur » : pour nommer le mode dans un échec.
    pub name: &'static str,
    /// Ce qui précède les chemins de Jellyfin : rien en direct, le proxy sinon.
    prefix: &'static str,
    origin: &'static str,
    /// Les requêtes d'avant le test (l'ouverture de la session) ne comptent pas.
    from: usize,
}

/// Le mode direct (Jellyfin seul, jeton du compte), puis le mode serveur
/// (Jellyfin par le proxy du serveur Tentacle).
pub fn both_modes() -> [Mode; 2] {
    [Mode::direct(), Mode::server()]
}

impl Mode {
    fn of(host: TestHost, name: &'static str, prefix: &'static str, origin: &'static str) -> Self {
        Self {
            from: host.http.requests().len(),
            host,
            name,
            prefix,
            origin,
        }
    }

    /// Une session en direct : Jellyfin seul, jeton du compte.
    pub fn direct() -> Self {
        Self::of(TestHost::with_direct_session(), "direct", "", TEST_JELLYFIN_URL)
    }

    /// Une session par le serveur Tentacle : Jellyfin par son proxy.
    pub fn server() -> Self {
        Self::of(
            TestHost::with_server_session(),
            "serveur",
            "/api/jellyfin",
            TEST_SERVER_URL,
        )
    }

    /// Une intention du domaine `playback`, par la porte ; rend ses données.
    pub fn ask(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("playback");
        let reply = self.host.ask(intent);
        assert_eq!(reply["status"], "ok", "{} : {reply}", self.name);
        reply["data"].clone()
    }

    /// Jellyfin répond `status` à `method` + `path`.
    pub fn answer(&self, method: HttpMethod, path: &str, status: u16, body: &str) {
        self.host
            .http
            .json(method, &format!("{}{path}", self.prefix), status, body);
    }

    /// Jellyfin ne répond plus à `method` + `path` : panne de réseau.
    pub fn down(&self, method: HttpMethod, path: &str) {
        self.host
            .http
            .fail(method, &format!("{}{path}", self.prefix), TransportError::Unreachable);
    }

    /// Jellyfin prend tout ce que le suivi de lecture lui envoie.
    pub fn accept_reports(&self) {
        for path in [
            "/Sessions/Playing",
            "/Sessions/Playing/Progress",
            "/Sessions/Playing/Stopped",
        ] {
            self.answer(HttpMethod::Post, path, 204, "");
        }
        self.answer(HttpMethod::Delete, "/Videos/ActiveEncodings", 204, "");
    }

    fn to_jellyfin(&self, request: &HttpRequest) -> bool {
        request.url.starts_with(self.origin) && path_and_query(&request.url).starts_with(self.prefix)
    }

    /// Ce qui a été demandé à Jellyfin depuis le début du test, dans l'ordre :
    /// « MÉTHODE chemin », et le corps tel qu'il est parti.
    pub fn sent(&self) -> Vec<(String, String)> {
        let requests = self.host.http.requests();
        requests
            .iter()
            .skip(self.from)
            .filter(|request| self.to_jellyfin(request))
            .map(|request| {
                let path = &path_and_query(&request.url)[self.prefix.len()..];
                let body = request.body.clone().unwrap_or_default();
                (
                    format!("{} {path}", request.method.as_str()),
                    String::from_utf8(body).unwrap_or_default(),
                )
            })
            .collect()
    }

    /// Les « MÉTHODE chemin » demandés, sans les corps.
    pub fn sent_lines(&self) -> Vec<String> {
        self.sent().into_iter().map(|(line, _)| line).collect()
    }

    /// Chaque requête à Jellyfin porte le jeton du compte, par l'en-tête de
    /// son mode — jamais dans l'adresse.
    pub fn assert_authenticated(&self) {
        let requests = self.host.http.requests();
        for request in requests
            .iter()
            .skip(self.from)
            .filter(|request| self.to_jellyfin(request))
        {
            let carried = match self.prefix {
                "" => request
                    .header_value("Authorization")
                    .is_some_and(|header| header.contains(&format!(r#"Token="{TEST_TOKEN}""#))),
                _ => request.header_value("X-Emby-Token") == Some(TEST_TOKEN),
            };
            assert!(carried, "{} : {} sans jeton", self.name, request.url);
            assert!(
                !request.url.contains(TEST_TOKEN),
                "{} : jeton dans l'adresse",
                self.name
            );
        }
    }

    /// L'identifiant d'appareil que la session présente à Jellyfin.
    pub fn device_id(&self) -> String {
        let jellyfin = self.host.context().jellyfin().expect("une session est ouverte");
        jellyfin.access().identity.device_id.clone()
    }
}

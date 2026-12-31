//! Des SESSIONS toutes faites pour les tests des domaines : un cœur où
//! quelqu'un est déjà connecté, en direct ou par le serveur Tentacle.

use serde_json::json;

use super::TestHost;

/// Le Jellyfin des tests, joint en direct.
pub const TEST_JELLYFIN_URL: &str = "https://jellyfin.test";
/// Le serveur Tentacle des tests ; son proxy Jellyfin : `…/api/jellyfin`.
pub const TEST_SERVER_URL: &str = "https://tentacle.test";
pub const TEST_USER_ID: &str = "11111111111111111111111111111111";
pub const TEST_USER_NAME: &str = "Knaoxtest";
pub const TEST_SERVER_ID: &str = "00000000000000000000000000000000";
/// Un jeton FACTICE : celui que les requêtes des tests doivent porter.
pub const TEST_TOKEN: &str = "jeton-factice-de-test";

impl TestHost {
    /// Un cœur où une session EN DIRECT est ouverte : `context.jellyfin()`
    /// parle à `TEST_JELLYFIN_URL`, `context.tentacle()` refuse (`no_server`).
    pub fn with_direct_session() -> Self {
        Self::with_direct_session_prepared(|_| {})
    }

    /// La même, la plateforme PRÉPARÉE avant la reprise de la session (sans coffre, en panne…).
    pub fn with_direct_session_prepared(prepare: impl FnOnce(&Self)) -> Self {
        let host = Self::new();
        prepare(&host);
        host.sign_in();
        let direct = json!({ "baseUrl": TEST_JELLYFIN_URL, "serverId": TEST_SERVER_ID, "deviceId": "graine-de-test-0000000000000000" });
        host.platform.set_item("tentacle_direct_session", &direct.to_string());
        host.resume();
        host
    }

    /// Un cœur où une session PAR LE SERVEUR TENTACLE est ouverte :
    /// `context.jellyfin()` passe par `TEST_SERVER_URL/api/jellyfin`,
    /// `context.tentacle()` parle à `TEST_SERVER_URL`.
    pub fn with_server_session() -> Self {
        Self::with_server_session_prepared(|_| {})
    }

    /// La même, la plateforme PRÉPARÉE avant la reprise : l'appareil ne se demande qu'une fois.
    pub fn with_server_session_prepared(prepare: impl FnOnce(&Self)) -> Self {
        let host = Self::new();
        prepare(&host);
        host.sign_in();
        host.platform.set_item("tentacle_server_url", TEST_SERVER_URL);
        host.resume();
        host
    }

    /// Par le serveur Tentacle, au nom d'un administrateur.
    pub fn with_admin_session() -> Self {
        let host = Self::new();
        host.sign_in_as(true);
        host.platform.set_item("tentacle_server_url", TEST_SERVER_URL);
        host.resume();
        host
    }

    fn sign_in(&self) {
        self.sign_in_as(false);
    }

    fn sign_in_as(&self, admin: bool) {
        let user = json!({ "Id": TEST_USER_ID, "Name": TEST_USER_NAME, "ServerId": TEST_SERVER_ID,
            "Policy": { "IsAdministrator": admin } });
        self.platform.set_item("tentacle_device_id", "graine-de-test");
        self.platform.set_item("tentacle_token", TEST_TOKEN);
        self.platform.set_item("tentacle_user", &user.to_string());
    }

    fn resume(&self) {
        let restored = self.ask(json!({ "domain": "session", "type": "restore" }));
        assert_eq!(
            restored["data"]["userId"], TEST_USER_ID,
            "la session de test ne s'ouvre pas : {restored}"
        );
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::host::HttpMethod;
    use crate::session::{Provider, SessionMode, TentacleError};

    #[test]
    fn a_ready_made_direct_session_talks_to_jellyfin_only() {
        let host = TestHost::with_direct_session();
        let context = host.context();
        assert_eq!(context.session.mode(), Some(SessionMode::Direct));
        assert_eq!(context.tentacle().err(), Some(TentacleError::NoServer));
        host.http.json(HttpMethod::Get, "/Items", 200, r#"{"Items":[]}"#);
        let items: Value = host
            .block_on(context.jellyfin().unwrap().get("/Items", &[("Limit", "1")]))
            .unwrap();
        assert_eq!(items["Items"], serde_json::json!([]));
        assert_eq!(host.http.last().unwrap().url, "https://jellyfin.test/Items?Limit=1");
    }

    #[test]
    fn a_ready_made_server_session_has_both_providers() {
        let host = TestHost::with_server_session();
        let context = host.context();
        assert!(context.session.has(Provider::Tentacle) && context.session.has(Provider::Jellyfin));
        assert_eq!(
            context.jellyfin().unwrap().access().base_url,
            "https://tentacle.test/api/jellyfin"
        );
        assert_eq!(context.tentacle().unwrap().access().token.as_deref(), Some(TEST_TOKEN));
    }
}

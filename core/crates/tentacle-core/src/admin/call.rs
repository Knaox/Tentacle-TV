//! Les APPELS des pages d'administration (utilisateurs, invitations,
//! sessions, services, accès à distance, métadonnées, extensions…), par le
//! client du serveur de la session. Le contrat du serveur est GELÉ : la page
//! dit la route et le corps de l'ancien web, le cœur les relaie avec le
//! jeton de la session et rend la réponse, ou un refus d'une liste fermée.
//!
//! Bornées : seules les routes d'administration passent (`ADMIN_PREFIXES`) —
//! jamais une adresse complète, jamais un `..`. C'est le serveur qui juge les
//! droits (`requirePersonalAdmin`) ; le cœur n'en ajoute ni n'en retire.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::TentacleError;

/// Les familles de routes que l'administration emploie.
pub const ADMIN_PREFIXES: [&str; 6] = [
    "/api/admin/",
    "/api/invites",
    "/api/plugins",
    "/api/tickets",
    "/api/family",
    "/api/pair/",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "UPPERCASE")]
#[ts(export, rename = "AdminCallMethod")]
pub enum CallMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl From<CallMethod> for HttpMethod {
    fn from(method: CallMethod) -> Self {
        match method {
            CallMethod::Get => HttpMethod::Get,
            CallMethod::Post => HttpMethod::Post,
            CallMethod::Put => HttpMethod::Put,
            CallMethod::Patch => HttpMethod::Patch,
            CallMethod::Delete => HttpMethod::Delete,
        }
    }
}

/// Les routes EXACTES qu'elle lit en plus : `/api/health` (public), pour guetter le retour du
/// serveur après un redémarrage demandé par l'administration (son `bootId` change).
pub const ADMIN_EXACT_ROUTES: [&str; 1] = ["/api/health"];

/// La route est-elle d'administration, et sans détour ?
pub fn admin_route_allowed(path: &str) -> bool {
    let route = path.split(['?', '#']).next().unwrap_or("");
    path.starts_with('/')
        && !path.contains("://")
        && !route.split('/').any(|part| part == ".." || part == ".")
        && !path.chars().any(|c| c.is_control() || c == '\\')
        && (ADMIN_EXACT_ROUTES.contains(&route)
            || ADMIN_PREFIXES
                .iter()
                .any(|prefix| route.starts_with(prefix) || route == prefix.trim_end_matches('/')))
}

/// Relaie un appel d'administration et rend son JSON (`null` sans corps).
pub async fn admin_call(
    context: &CoreContext,
    method: CallMethod,
    path: &str,
    body: Option<&Value>,
) -> Result<Value, Refusal> {
    if !admin_route_allowed(path) {
        return Err(Refusal("invalid_route"));
    }
    let server = context.tentacle()?;
    let mut request = server.request(method.into(), path, &[]);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = server.send(request, path).await.map_err(Refusal::from)?;
    if response.body.is_empty() {
        return Ok(Value::Null);
    }
    response.json::<Value>().ok_or(Refusal::from(TentacleError::Unreadable))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;
    use serde_json::json;

    #[test]
    fn only_admin_routes_pass() {
        assert!(admin_route_allowed("/api/admin/users"));
        assert!(admin_route_allowed("/api/invites"));
        assert!(admin_route_allowed("/api/plugins/vigie/admin?x=1"));
        assert!(!admin_route_allowed("/api/auth/login"));
        // `/api/health` seul, jamais ce qui le prolonge.
        assert!(admin_route_allowed("/api/health"));
        assert!(!admin_route_allowed("/api/healthz"));
        assert!(!admin_route_allowed("/api/health/../auth/login"));
        assert!(!admin_route_allowed("https://evil.test/api/admin/users"));
        assert!(!admin_route_allowed("/api/admin/../auth/login"));
        assert!(!admin_route_allowed("api/admin/users"));
        assert!(!admin_route_allowed("/api/invitesx/../x"));
    }

    #[test]
    fn the_call_is_relayed_with_the_session() {
        let host = TestHost::with_server_session();
        host.http
            .json(HttpMethod::Get, "/api/admin/users", 200, r#"[{"id":"u"}]"#);
        let reply = host.ask(json!({ "domain": "admin", "type": "call", "method": "GET", "path": "/api/admin/users" }));
        assert_eq!(reply["data"], json!([{ "id": "u" }]), "{reply}");
        host.http.json(HttpMethod::Delete, "/api/admin/users/u", 403, "{}");
        let refused =
            host.ask(json!({ "domain": "admin", "type": "call", "method": "DELETE", "path": "/api/admin/users/u" }));
        assert_eq!(refused["code"], "server_forbidden");
        let bogus = host.ask(json!({ "domain": "admin", "type": "call", "method": "GET", "path": "/api/auth/me" }));
        assert_eq!(bogus["code"], "invalid_route");
    }
}

//! « Partager ma liste », « Partager mes titres likés », « Partager mes statistiques » se
//! proposent-ils ? — `usePublicSharingAllowed` (api-client) : le droit « Partage public » de la
//! SESSION (`mayShow(abilities, "publicSharing")`) ET celui du compte chez Jellyfin
//! (`/api/share/access`, quand le serveur déclare `share.publicRight`) ; rien tant que la
//! configuration n'a pas répondu. Le partage vit sur le serveur (`community.share`) : en direct,
//! jamais — la porte disait « oui » faute de capacité à lire.

use serde_json::Value;

use super::share::access;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::session::SessionMode;

const ABILITIES_CAPABILITY: &str = "account.abilities";
const ABILITIES_PATH: &str = "/api/account/abilities";

/// `mayShow(useAccountAbilities(), "publicSharing")` : un serveur d'avant `account.abilities`, oui ;
/// une réponse absente ou illisible, non (rien ne se montre avant que le serveur l'ait dit).
async fn session_may_share(context: &CoreContext) -> bool {
    if !context.capabilities.server_has(ABILITIES_CAPABILITY) {
        return true;
    }
    let Ok(server) = context.tentacle() else {
        return false;
    };
    let request = server.request(HttpMethod::Get, ABILITIES_PATH, &[]);
    match context.host.http.send(request).await {
        Ok(response) if response.is_success() => serde_json::from_slice::<Value>(&response.body)
            .ok()
            .and_then(|answer| answer.get("publicSharing").and_then(Value::as_bool))
            .unwrap_or(false),
        _ => false,
    }
}

/// Le partage public se propose-t-il à ce compte ?
pub async fn public_sharing_allowed(context: &CoreContext) -> bool {
    if context.session.mode() != Some(SessionMode::Server) || !context.capabilities.settled() {
        return false;
    }
    session_may_share(context).await && access(context).await.unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::host::HttpMethod;
    use crate::host::testing::{TestHost, json_response, path_and_query};

    fn share_access(host: &TestHost) -> Value {
        host.ask(json!({ "domain": "community", "type": "shareAccess" }))
    }

    /// Un serveur qui déclare `capabilities`, et répond `abilities` et `access`.
    fn server(capabilities: &[&str], abilities: bool, access: bool) -> TestHost {
        let host = TestHost::with_server_session();
        let config = json!({ "version": "1.50.0", "capabilities": capabilities }).to_string();
        host.http.handle(move |request| {
            let body = match (request.method, path_and_query(&request.url)) {
                (HttpMethod::Get, "/api/config") => return Some(Ok(json_response(200, &config))),
                (HttpMethod::Get, "/api/account/abilities") => json!({ "publicSharing": abilities }),
                (HttpMethod::Get, "/api/share/access") => json!({ "publicSharing": access }),
                _ => return None,
            };
            Some(Ok(json_response(200, &body.to_string())))
        });
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        host
    }

    #[test]
    fn in_direct_mode_nothing_is_shared() {
        let host = TestHost::with_direct_session();
        assert_eq!(share_access(&host)["data"], false);
        assert!(host.http.requests().is_empty(), "aucun serveur à interroger");
    }

    #[test]
    fn a_server_from_before_the_right_lets_everyone_share() {
        let host = server(&[], false, false);
        assert_eq!(share_access(&host)["data"], true);
    }

    #[test]
    fn a_governing_server_needs_both_the_session_and_the_account_right() {
        let both = ["share.publicRight", "account.abilities"];
        assert_eq!(share_access(&server(&both, true, true))["data"], true);
        assert_eq!(
            share_access(&server(&both, false, true))["data"],
            false,
            "la session n'a pas le droit"
        );
        assert_eq!(
            share_access(&server(&both, true, false))["data"],
            false,
            "le compte n'a pas le droit"
        );
        // Sans `account.abilities`, seul `/access` décide.
        assert_eq!(share_access(&server(&["share.publicRight"], false, true))["data"], true);
    }
}

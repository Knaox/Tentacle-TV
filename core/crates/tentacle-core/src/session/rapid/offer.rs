//! Ce que le NOUVEL appareil apprend d'un serveur AVANT de demander un code : la
//! connexion rapide y existe-t-elle (`rapid/offer`), et quelle adresse son QR code
//! doit porter (I-14).
//!
//! - L'entrée « Utiliser la connexion rapide » ne paraît que si le serveur DÉCLARE
//!   `account.quickConnect` et que son administration la laisse ouverte aux sessions
//!   de compte (`features.quickConnect` : `enabled`, `account`) — jamais une option
//!   que le serveur ne sait pas faire (règle des capacités) ; un serveur d'avant, ou
//!   muet, ne l'offre pas.
//! - Le QR porte l'adresse du SERVEUR de l'utilisateur : son lien public quand il en
//!   déclare un en HTTPS (`publicUrl` de `/api/config`, joignable de partout), sinon
//!   l'adresse par laquelle l'appareil lui parle. Jamais le site de Tentacle.

use serde_json::Value;

use crate::capabilities::resolve_server_capabilities;
use crate::context::CoreContext;
use crate::host::HttpRequest;
use crate::net::normalize_base_url;

const CAPABILITY: &str = "account.quickConnect";

/// `GET <serveur>/api/config` (publique) ; rien devant une panne ou un corps illisible.
pub(super) async fn server_config(context: &CoreContext, server_url: &str) -> Option<Value> {
    let request = HttpRequest::get(format!("{}/api/config", normalize_base_url(server_url)))
        .timeout(context.net.request_timeout_ms());
    let response = context.host.http.send(request).await.ok()?;
    response.is_success().then(|| response.json::<Value>()).flatten()
}

/// La règle, sur une configuration lue : capacité déclarée ET fonction ouverte aux comptes.
pub(super) fn offered_by(config: &Value) -> bool {
    let flag = |name: &str| {
        config
            .pointer(&format!("/features/quickConnect/{name}"))
            .and_then(Value::as_bool)
            == Some(true)
    };
    resolve_server_capabilities(config).contains(&CAPABILITY) && flag("enabled") && flag("account")
}

/// `rapid/offer` — l'entrée existe-t-elle pour ce serveur ?
pub async fn offer(context: &CoreContext, server_url: &str) -> bool {
    server_config(context, server_url)
        .await
        .is_some_and(|config| offered_by(&config))
}

/// L'adresse que le QR code porte : le lien public en HTTPS, sinon celle employée.
pub(super) fn link_address(server_url: &str, config: Option<&Value>) -> String {
    config
        .and_then(|config| config.get("publicUrl"))
        .and_then(Value::as_str)
        .map(|url| normalize_base_url(url.trim()))
        .filter(|url| url.starts_with("https://") && url.len() > "https://".len())
        .map_or_else(|| normalize_base_url(server_url).to_owned(), str::to_owned)
}

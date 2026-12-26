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

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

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

/// Ce qu'un nouvel appareil peut faire devant ce serveur, sans mot de passe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidWays {
    /// Afficher un code qu'un appareil connecté valide (`rapid/start`) : ce que dit aussi `rapid/offer`.
    pub show_code: bool,
    /// Lire le code d'un appareil connecté : le taper (`rapid/join`), ou viser son QR code.
    pub join: bool,
}

/// `rapid/ways` — les deux sens, en une demande ; un serveur d'avant, ou muet : aucun.
pub async fn ways(context: &CoreContext, server_url: &str) -> RapidWays {
    let config = server_config(context, server_url).await;
    let show_code = config.as_ref().is_some_and(offered_by);
    let invites = |config: &Value| resolve_server_capabilities(config).contains(&super::invite::CAPABILITY);
    RapidWays {
        show_code,
        join: show_code && config.as_ref().is_some_and(invites),
    }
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

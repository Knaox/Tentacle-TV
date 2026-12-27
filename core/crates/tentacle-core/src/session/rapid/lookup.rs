//! CHERCHER la demande d'un appareil neuf, depuis un appareil connecté : le code tapé, ou le lien de son QR code
//! (qui porte aussi sa clé, et l'adresse du serveur qui l'a donné). Puis `approve.rs` : « Connecter », ou non.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::approve::{RapidRequest, refusal_of};
use super::codes::{parse_code, parse_link};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::net::normalize_base_url;

/// Dit d'ici, jamais par le serveur : le QR code vient d'un AUTRE serveur que celui de la session.
const OTHER_SERVER: &str = "other_server";

/// L'issue d'une recherche. ⚠️ L'étiquette est `outcome`, jamais `kind` : la demande trouvée porte
/// déjà un champ `kind` (la sorte d'appareil), que l'étiquette écraserait.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidLookup {
    Found(RapidRequest),
    /// Ni six chiffres, ni huit signes dont la clé de contrôle tient : rien n'a été demandé.
    BadCode,
    /// Le refus du serveur, par son code.
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
}

/// Cette adresse n'est pas celle du serveur de la session. Elle ne prouve rien (un serveur en a plusieurs) : elle
/// n'explique qu'un code que le nôtre ne connaît pas.
fn elsewhere(context: &CoreContext, url: &str) -> bool {
    context
        .session
        .current()
        .and_then(|session| session.server.as_ref().map(|server| server.server_url.clone()))
        .is_some_and(|own| !normalize_base_url(&own).eq_ignore_ascii_case(normalize_base_url(url)))
}

/// `rapid/lookup` : un code tapé, ou le lien d'un QR code (qui porte aussi la clé de l'appareil).
pub async fn lookup(context: &CoreContext, input: &str) -> Result<RapidLookup, Refusal> {
    let link = parse_link(input.trim());
    let typed = link.as_ref().map_or(input, |link| link.code.as_str());
    let Some((_, code)) = parse_code(typed) else {
        return Ok(RapidLookup::BadCode);
    };
    let mut body = json!({ "code": code });
    if let Some(key) = link.as_ref().and_then(|link| link.key.as_ref()) {
        body["key"] = json!(key);
    }
    let server = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let request = server
        .request(HttpMethod::Post, "/api/quick-connect/lookup", &[])
        .json(&body);
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        let code = match refusal_of(response.status, &response.body) {
            // Un code inconnu ici, et un QR code qui nomme un autre serveur : c'est de là qu'il vient.
            "unknown_code"
                if link
                    .and_then(|link| link.server_url)
                    .is_some_and(|url| elsewhere(context, &url)) =>
            {
                OTHER_SERVER
            }
            code => code,
        };
        return Ok(RapidLookup::Refused { code });
    }
    response
        .json::<RapidRequest>()
        .map(RapidLookup::Found)
        .ok_or(Refusal("server_unreadable"))
}

//! Ce qu'un Jellyfin dit à tout le monde avant la connexion : les comptes
//! qu'il MONTRE (`/Users/Public` — ceux que l'administrateur n'a pas cachés ;
//! souvent aucun) et si Quick Connect est ouvert (`/QuickConnect/Enabled`).
//! Sans jeton : ni identité ni clé ne partent.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpRequest;
use crate::net::normalize_base_url;

const PUBLIC_TIMEOUT_MS: u32 = 8_000;
/// Un écran de connexion n'en montre pas davantage.
const MAX_PUBLIC_USERS: usize = 50;

/// Un compte montré : de quoi dessiner sa tuile et préremplir son nom.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectPublicUser")]
pub struct PublicUser {
    pub id: String,
    pub name: String,
    /// Le portrait : `<baseUrl>/Users/<id>/Images/Primary?tag=<imageTag>`.
    pub image_tag: Option<String>,
    /// Faux : le compte n'a pas de mot de passe (le champ peut rester vide).
    pub has_password: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawUser {
    id: Option<String>,
    name: Option<String>,
    primary_image_tag: Option<String>,
    has_password: Option<bool>,
    has_configured_password: Option<bool>,
}

fn base_of(raw: &str) -> Result<String, Refusal> {
    let url = normalize_base_url(raw);
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        Ok(url.to_owned())
    } else {
        Err(Refusal("invalid_url"))
    }
}

async fn get(context: &CoreContext, base_url: &str, path: &str) -> Result<Vec<u8>, Refusal> {
    let request = HttpRequest::get(format!("{}{path}", base_of(base_url)?))
        .header("Accept", "application/json")
        .timeout(PUBLIC_TIMEOUT_MS);
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(Refusal("jellyfin_unavailable"));
    }
    Ok(response.body)
}

/// Lit `/Users/Public` ; une entrée sans identifiant ni nom est écartée.
pub fn read_public_users(body: &[u8]) -> Result<Vec<PublicUser>, Refusal> {
    let raw: Vec<RawUser> = serde_json::from_slice(body).map_err(|_| Refusal("jellyfin_unreadable"))?;
    Ok(raw
        .into_iter()
        .filter_map(|user| {
            let id = user.id.filter(|id| !id.is_empty())?;
            let name = user.name.filter(|name| !name.trim().is_empty())?;
            Some(PublicUser {
                id,
                name,
                image_tag: user.primary_image_tag.filter(|tag| !tag.is_empty()),
                // `HasConfiguredPassword` d'abord (10.11) ; un serveur muet compte comme protégé.
                has_password: user.has_configured_password.or(user.has_password).unwrap_or(true),
            })
        })
        .take(MAX_PUBLIC_USERS)
        .collect())
}

/// `connect/publicUsers`.
pub async fn public_users(context: &CoreContext, base_url: &str) -> Result<Vec<PublicUser>, Refusal> {
    read_public_users(&get(context, base_url, "/Users/Public").await?)
}

/// `connect/quickConnectEnabled` : `true` seulement si Jellyfin le dit.
pub async fn quick_connect_enabled(context: &CoreContext, base_url: &str) -> Result<bool, Refusal> {
    let body = get(context, base_url, "/QuickConnect/Enabled").await?;
    Ok(serde_json::from_slice::<bool>(&body).unwrap_or(false))
}

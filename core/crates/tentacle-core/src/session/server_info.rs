//! `GET /System/Info/Public` — qui est ce serveur, sans jeton.
//!
//! Fait mesuré (docs/PANNE-JELLYFIN.md) : pendant son démarrage, Jellyfin
//! 10.11 répond 200 SANS `Id`. Un serveur n'est donc « prêt » que s'il rend
//! son identifiant — jamais sur la foi du seul code 200.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::host::{Host, HttpRequest, TransportError};
use crate::jellyfin::normalize_base_url;

/// Ce que Jellyfin dit de lui à tout le monde.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PublicInfo {
    /// L'identifiant du serveur ; absent tant qu'il démarre.
    pub id: Option<String>,
    pub version: Option<String>,
    pub server_name: Option<String>,
    /// Vrai seulement si le serveur a rendu son identifiant.
    pub ready: bool,
}

/// La réponse de Jellyfin, dans SES noms de champs.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawPublicInfo {
    id: Option<String>,
    version: Option<String>,
    server_name: Option<String>,
}

/// Pourquoi l'identité n'a pas pu être lue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicInfoError {
    Transport(TransportError),
    /// Le serveur a répondu autre chose qu'un succès.
    Status(u16),
    /// La réponse n'est pas celle d'un Jellyfin.
    NotJellyfin,
}

impl PublicInfoError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Transport(error) => error.code(),
            Self::Status(_) => "http_status",
            Self::NotJellyfin => "not_jellyfin",
        }
    }
}

pub async fn fetch_public_info(host: &Host, base_url: &str) -> Result<PublicInfo, PublicInfoError> {
    let url = format!("{}/System/Info/Public", normalize_base_url(base_url));
    let request = HttpRequest::get(url).header("Accept", "application/json");
    let response = host.http.send(request).await.map_err(PublicInfoError::Transport)?;
    if !response.is_success() {
        return Err(PublicInfoError::Status(response.status));
    }
    parse_public_info(&response.body)
}

pub(in crate::session) fn parse_public_info(body: &[u8]) -> Result<PublicInfo, PublicInfoError> {
    let raw: RawPublicInfo = serde_json::from_slice(body).map_err(|_| PublicInfoError::NotJellyfin)?;
    let id = raw.id.filter(|id| !id.is_empty());
    Ok(PublicInfo {
        ready: id.is_some(),
        id,
        version: raw.version,
        server_name: raw.server_name,
    })
}

/// La version que le serveur Tentacle de la session a dite, avec le serveur qui l'a dite.
#[derive(Default)]
struct TentacleVersion(Option<(String, String)>);

/// La configuration du serveur vient d'être lue (`capabilities`) : sa version, retenue. Un échec garde la dernière connue.
pub(super) fn config_read(context: &CoreContext, config: Option<&Value>) {
    let version = config.and_then(|config| match config.get("version")? {
        Value::String(version) => Some(version.clone()),
        Value::Number(version) => Some(version.to_string()),
        _ => None,
    });
    if let (Some(version), Some(url)) = (version, server_url(context)) {
        context.with_state(|known: &mut TentacleVersion| known.0 = Some((url, version)));
    }
}

fn server_url(context: &CoreContext) -> Option<String> {
    Some(context.session.current()?.server.as_ref()?.server_url.clone())
}

/// `session/serverVersion`.
pub(crate) fn tentacle_version(context: &CoreContext) -> Option<String> {
    let here = server_url(context)?;
    context
        .read_state(|known: &TentacleVersion| known.0.clone())
        .and_then(|(url, version)| (url == here).then_some(version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_with_its_id_is_ready() {
        let body = br#"{"LocalAddress":"http://10.0.0.2:8096","ServerName":"Salon","Version":"10.11.0","ProductName":"Jellyfin Server","Id":"abc123","StartupWizardCompleted":true}"#;
        let info = parse_public_info(body).unwrap();
        assert_eq!(info.id.as_deref(), Some("abc123"));
        assert_eq!(info.version.as_deref(), Some("10.11.0"));
        assert!(info.ready);
    }

    #[test]
    fn a_starting_server_answers_without_id_and_is_not_ready() {
        let info = parse_public_info(br#"{"ServerName":"Salon","Version":"10.11.0"}"#).unwrap();
        assert_eq!(info.id, None);
        assert!(!info.ready);
    }

    #[test]
    fn something_else_than_jellyfin_is_refused() {
        assert_eq!(parse_public_info(b"<html>").unwrap_err(), PublicInfoError::NotJellyfin);
    }
}

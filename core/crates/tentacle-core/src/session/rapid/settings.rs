//! Les RÉGLAGES de la connexion rapide, pour l'administration (un administrateur
//! en session personnelle : le serveur le juge) — ce qu'elle peut couper : la
//! connexion rapide elle-même, les sessions de COMPTE par code (sinon : les
//! téléviseurs seulement), le passage par le relais
//! (`GET|PUT /api/quick-connect/settings`). C'est un réglage, pas une capacité
//! (`CLAUDE.md`, « Capacité ≠ réglage ») : rien sans la capacité.
//!
//! `settings` = ce qui est RÉGLÉ ; `features` = ce qui marche VRAIMENT — la
//! connexion rapide coupée éteint tout, Quick Connect coupé sur Jellyfin éteint
//! les sessions de compte. L'écran dit l'écart en mots.
//!
//! ⚠️ Les noms de ce fichier traversent la porte : ils ne se renomment pas.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::approve::server_declares;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

const PATH: &str = "/api/quick-connect/settings";

/// Les trois interrupteurs (tous allumés d'office au serveur).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidSwitches {
    /// La connexion rapide elle-même.
    pub enabled: bool,
    /// Les sessions de COMPTE par code (téléphone, ordinateur) ; sinon les téléviseurs seulement.
    pub account: bool,
    /// Le passage par le relais (à distance, ou serveur introuvable sur le réseau).
    pub relay: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidSettings {
    /// Ce que l'administration a réglé.
    pub settings: RapidSwitches,
    /// Ce qui marche vraiment (`/api/config` → `features.quickConnect`).
    pub features: RapidSwitches,
}

/// Un serveur qui déclare la capacité, dans une session de serveur ; sinon `rapid_unavailable`.
async fn guard(context: &CoreContext) -> Result<(), Refusal> {
    if server_declares(context).await {
        Ok(())
    } else {
        Err(Refusal("rapid_unavailable"))
    }
}

/// `rapid/settings`.
pub async fn read(context: &CoreContext) -> Result<RapidSettings, Refusal> {
    guard(context).await?;
    let server = context.tentacle()?;
    Ok(server.get(PATH).await?)
}

/// `rapid/saveSettings` : seuls les interrupteurs donnés changent ; les réglages relus.
pub async fn save(
    context: &CoreContext,
    enabled: Option<bool>,
    account: Option<bool>,
    relay: Option<bool>,
) -> Result<RapidSettings, Refusal> {
    guard(context).await?;
    let mut body = Map::new();
    for (name, value) in [("enabled", enabled), ("account", account), ("relay", relay)] {
        if let Some(value) = value {
            body.insert(name.to_owned(), Value::Bool(value));
        }
    }
    let server = context.tentacle()?;
    server.write(HttpMethod::Put, PATH, Some(&Value::Object(body))).await?;
    read(context).await
}

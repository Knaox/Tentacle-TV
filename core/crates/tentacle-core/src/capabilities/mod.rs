//! Les CAPACITÉS — ce qui s'affiche se lit dans une déclaration, jamais dans
//! un numéro de version.
//!
//! Deux étages :
//! - ce que le SERVEUR Tentacle déclare (`table`, `resolve`) — portage à
//!   l'identique de `serverCapabilities.ts` (shared), parité prouvée sur les
//!   cas communs de `core/parity/capabilities/` ; `state` le tient à jour pour
//!   la session en cours ;
//! - ce que le CŒUR sait faire ici (`features`) : pour chaque fonction, le
//!   meilleur fournisseur disponible — Jellyfin en direct, le serveur, ou le
//!   cœur seul. En mode serveur, les clés du serveur gardent exactement leur
//!   rôle.

mod features;
mod resolve;
mod state;
mod table;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

pub use features::{Feature, FeatureState, Situation, Supply, problems, provider_of, registry, state_of};
pub use resolve::{
    is_server_capability, missing_server_capabilities, newest_missing_since, resolve_server_capabilities,
    server_capabilities_at,
};
pub use state::{CapabilitiesState, refresh_now, session_changed};
pub use table::SERVER_CAPABILITIES;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum CapabilitiesIntent {
    /// Les capacités d'un serveur d'après son `GET /api/config`.
    #[serde(rename = "resolve")]
    Resolve {
        #[ts(type = "unknown")]
        source: serde_json::Value,
    },
    /// Les fonctions du cœur pour la session en cours : disponibles ou non,
    /// et par quel fournisseur.
    #[serde(rename = "features")]
    Features,
    /// Relit ce que le serveur de la session déclare, puis rend les fonctions.
    #[serde(rename = "refresh")]
    Refresh,
}

/// Ce que la règle des capacités rend.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CapabilitiesResolved {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub capabilities: Vec<&'static str>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub missing: Vec<&'static str>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub newest_missing_since: Option<crate::wire::FixedStr>,
}

/// Les fonctions du cœur, pour la session en cours.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FeaturesView {
    /// Faux tant que le serveur de la session n'a pas dit ce qu'il sait
    /// faire : ne rien afficher de ce qui en dépend, ni la fonction ni son
    /// absence. Toujours vrai en direct.
    pub settled: bool,
    pub features: Vec<FeatureState>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum CapabilitiesAnswer {
    #[serde(rename = "resolve")]
    Resolve(CapabilitiesResolved),
    #[serde(rename = "features")]
    Features(FeaturesView),
    #[serde(rename = "refresh")]
    Refresh(FeaturesView),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum CapabilitiesEvent {
    /// Ce que le cœur sait faire a changé : la session, ou ce que son serveur
    /// déclare.
    #[serde(rename = "changed")]
    Changed(FeaturesView),
}

pub async fn handle(context: &CoreContext, intent: CapabilitiesIntent) -> Result<CapabilitiesAnswer, Refusal> {
    match intent {
        CapabilitiesIntent::Resolve { source } => {
            let capabilities = resolve_server_capabilities(&source);
            Ok(CapabilitiesAnswer::Resolve(CapabilitiesResolved {
                missing: missing_server_capabilities(&capabilities),
                newest_missing_since: newest_missing_since(&capabilities),
                capabilities,
            }))
        }
        CapabilitiesIntent::Features => Ok(CapabilitiesAnswer::Features(context.capabilities.features(context))),
        CapabilitiesIntent::Refresh => Ok(CapabilitiesAnswer::Refresh(state::refresh_now(context).await)),
    }
}

#[cfg(test)]
mod tests;

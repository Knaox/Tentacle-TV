//! Sur la porte : les DROITS de garder hors ligne en direct de Jellyfin (sans
//! serveur Tentacle), lus dans la politique du compte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::offline::direct;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineDirectIntent {
    /// Ce que le compte peut garder, d'après `GET /Users/Me` lu avec SON
    /// jeton — la même forme que `GET /api/downloads/capabilities` du serveur.
    #[serde(rename = "directCapabilities")]
    DirectCapabilities {
        #[ts(type = "unknown")]
        user: serde_json::Value,
    },
    /// Le compte peut-il garder CE titre ainsi ? `ancestors` : la réponse de
    /// `GET /Items/{id}/Ancestors` (sa bibliothèque s'y lit).
    #[serde(rename = "directMayKeep")]
    DirectMayKeep {
        #[ts(type = "unknown")]
        user: serde_json::Value,
        #[ts(type = "unknown")]
        ancestors: serde_json::Value,
        kind: OfflineKeepKind,
    },
}

/// Ce qu'on veut garder d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineKeepKind {
    /// Le fichier tel quel.
    Original,
    /// Un palier qui recompresse (`p1080`, `p720`, `p480`).
    Light,
    /// Le remux (`pmax`) : l'image recopiée, en MP4.
    Remux,
}

/// Les droits de garder, et les paliers de l'Allégé qu'ils ouvrent.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineDirectCapabilities {
    #[serde(flatten)]
    #[ts(flatten)]
    pub capabilities: direct::policy::DownloadCapabilities,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub light_presets: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineDirectAnswer {
    #[serde(rename = "directCapabilities")]
    DirectCapabilities(OfflineDirectCapabilities),
    #[serde(rename = "directMayKeep")]
    DirectMayKeep(bool),
}

pub fn handle(intent: OfflineDirectIntent) -> Result<OfflineDirectAnswer, Refusal> {
    use direct::policy::{
        KeepKind, capabilities_from_policy, library_id_from_ancestors, may_keep, policy_from_user, presets_for,
    };
    Ok(match intent {
        OfflineDirectIntent::DirectCapabilities { user } => {
            let capabilities = capabilities_from_policy(Some(&policy_from_user(&user)));
            OfflineDirectAnswer::DirectCapabilities(OfflineDirectCapabilities {
                light_presets: presets_for(&capabilities),
                capabilities,
            })
        }
        OfflineDirectIntent::DirectMayKeep { user, ancestors, kind } => {
            let policy = policy_from_user(&user);
            let library = library_id_from_ancestors(&ancestors);
            let kind = match kind {
                OfflineKeepKind::Original => KeepKind::Original,
                OfflineKeepKind::Light => KeepKind::Light,
                OfflineKeepKind::Remux => KeepKind::Remux,
            };
            OfflineDirectAnswer::DirectMayKeep(may_keep(Some(&policy), library.as_deref(), kind))
        }
    })
}

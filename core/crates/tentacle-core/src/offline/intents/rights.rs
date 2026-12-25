//! Sur la porte : À QUI appartient le hors ligne (le compte de l'appareil,
//! jamais le profil ouvert), ce qu'il en voit, et les VARIANTES d'un titre
//! qu'il peut garder (Original, Allégé) sur cette plateforme.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::offline::rights::{
    self, OfflineKeepAbilitiesState, OfflineKeepRight, OfflineOwner, OfflinePickerUnreachableExits,
    OfflinePickerUnreachableInput, OfflineSessionFallback, OfflineSessionFallbackInput, OfflineSessionStorage,
    OfflineSurface, OfflineSurfaceInput,
};
use crate::offline::rules::sync::OfflineDownloadCapabilities;
use crate::offline::rules::variants::{self, OfflinePlatformMediaSupport, OfflineVariantItem, OfflineVariantPlan};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineRightsIntent {
    /// Le propriétaire du hors ligne, lu dans le stockage de session (les
    /// clés `tentacle_*`, données telles quelles).
    #[serde(rename = "offlineOwner")]
    OfflineOwner { storage: OfflineSessionStorage },
    /// Le droit de garder : accordé, refusé, serveur d'avant, pas encore su.
    #[serde(rename = "keepRight", rename_all = "camelCase")]
    KeepRight {
        state: OfflineKeepAbilitiesState,
        #[serde(default)]
        #[ts(optional = nullable)]
        last_known: Option<bool>,
    },
    /// Le dernier mot du serveur retenu pour ce compte (`stored` : la valeur de la clé
    /// `tentacle_offline_keep_right`, telle quelle) ; `null` : il n'a jamais été dit.
    #[serde(rename = "lastKeepRight", rename_all = "camelCase")]
    LastKeepRight {
        #[serde(default)]
        #[ts(optional = nullable)]
        stored: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        account_id: Option<String>,
    },
    /// Ce que la session voit du hors ligne : rien, ou tout — et peut-elle garder.
    #[serde(rename = "offlineSurface")]
    OfflineSurface { input: OfflineSurfaceInput },
    /// Plus de connexion pendant un profil : revenir au compte, ou rester.
    #[serde(rename = "sessionFallback")]
    SessionFallback { input: OfflineSessionFallbackInput },
    /// « Qui regarde ? » injoignable : les sorties proposées.
    #[serde(rename = "pickerUnreachableExits")]
    PickerUnreachableExits { input: OfflinePickerUnreachableInput },
    /// Les variantes d'un titre qu'on peut garder ici, et celles qu'on écarte (avec leur raison).
    #[serde(rename = "offlineVariants")]
    OfflineVariants {
        item: Box<OfflineVariantItem>,
        platform: OfflinePlatformRef,
        capabilities: OfflineDownloadCapabilities,
    },
    /// La taille estimée d'un Allégé ; `null` : durée inconnue.
    #[serde(rename = "estimateLightSize", rename_all = "camelCase")]
    EstimateLightSize {
        #[serde(default)]
        #[ts(optional = nullable)]
        runtime_ticks: Option<f64>,
        preset_id: String,
    },
}

/// Ce que la plateforme sait lire d'un fichier gardé : une des tables du
/// cœur, par son nom, ou une table donnée par le client.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum OfflinePlatformRef {
    /// `iosLocal`, `androidLocal` (les deux moteurs réunis), `iosNative`,
    /// `iosMpv`, `androidNative`, `androidMpv`.
    Named(String),
    Support(Box<OfflinePlatformMediaSupport>),
}

const UNKNOWN_PLATFORM: Refusal = Refusal("unknown_platform");

fn platform_support(platform: OfflinePlatformRef) -> Result<OfflinePlatformMediaSupport, Refusal> {
    Ok(match platform {
        OfflinePlatformRef::Support(support) => *support,
        OfflinePlatformRef::Named(name) => match name.as_str() {
            "iosLocal" => variants::ios_local_support(),
            "androidLocal" => variants::android_local_support(),
            "iosNative" => variants::ios_native_support(),
            "iosMpv" => variants::ios_mpv_support(),
            "androidNative" => variants::android_native_support(),
            "androidMpv" => variants::android_mpv_support(),
            _ => return Err(UNKNOWN_PLATFORM),
        },
    })
}

/// Le propriétaire du hors ligne, et si la session en cours est un profil.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineOwnerReading {
    pub owner: Option<OfflineOwner>,
    pub profile_session: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineRightsAnswer {
    #[serde(rename = "offlineOwner")]
    OfflineOwner(OfflineOwnerReading),
    #[serde(rename = "keepRight")]
    KeepRight(OfflineKeepRight),
    #[serde(rename = "lastKeepRight")]
    LastKeepRight(Option<bool>),
    #[serde(rename = "offlineSurface")]
    OfflineSurface(OfflineSurface),
    #[serde(rename = "sessionFallback")]
    SessionFallback(OfflineSessionFallback),
    #[serde(rename = "pickerUnreachableExits")]
    PickerUnreachableExits(OfflinePickerUnreachableExits),
    #[serde(rename = "offlineVariants")]
    OfflineVariants(Box<OfflineVariantPlan>),
    #[serde(rename = "estimateLightSize")]
    EstimateLightSize(Option<f64>),
}

pub fn handle(intent: OfflineRightsIntent) -> Result<OfflineRightsAnswer, Refusal> {
    Ok(match intent {
        OfflineRightsIntent::OfflineOwner { storage } => OfflineRightsAnswer::OfflineOwner(OfflineOwnerReading {
            owner: rights::offline_owner_of(&storage),
            profile_session: rights::is_profile_session_in(&storage),
        }),
        OfflineRightsIntent::KeepRight { state, last_known } => {
            OfflineRightsAnswer::KeepRight(rights::keep_right_of(&state, last_known))
        }
        OfflineRightsIntent::LastKeepRight { stored, account_id } => {
            OfflineRightsAnswer::LastKeepRight(rights::last_keep_right(stored.as_deref(), account_id.as_deref()))
        }
        OfflineRightsIntent::OfflineSurface { input } => {
            OfflineRightsAnswer::OfflineSurface(rights::offline_surface_of(&input))
        }
        OfflineRightsIntent::SessionFallback { input } => {
            OfflineRightsAnswer::SessionFallback(rights::offline_session_fallback(&input))
        }
        OfflineRightsIntent::PickerUnreachableExits { input } => {
            OfflineRightsAnswer::PickerUnreachableExits(rights::picker_unreachable_exits(&input))
        }
        OfflineRightsIntent::OfflineVariants {
            item,
            platform,
            capabilities,
        } => OfflineRightsAnswer::OfflineVariants(Box::new(variants::offline_variants_for(
            &item,
            &platform_support(platform)?,
            &capabilities,
        ))),
        OfflineRightsIntent::EstimateLightSize {
            runtime_ticks,
            preset_id,
        } => OfflineRightsAnswer::EstimateLightSize(variants::estimate_light_size_bytes(runtime_ticks, &preset_id)),
    })
}

//! « Changer de profil » et « Demander qui regarde à l'ouverture » AVEC UN SERVEUR, pour les
//! écrans sans TypeScript — `useProfileMenuItems.tsx` (l'entrée du menu du compte) et
//! `useAskAtLaunch.ts` (Réglages › Famille) du bureau d'avant. Le choix « Ne plus proposer »
//! reste RÉVERSIBLE : rallumé, l'appareil n'en retient plus aucun ; éteint, il retient le
//! profil en cours.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::picker::{PickerListing, PickerStay, PickerStayState, picker_stay_state};
use super::picker_device::{PickerDeviceChoice, device_proposes, launch_allowed, launch_asked_by_server};
use super::picker_device_store::write_choice;
use super::picker_door::{keys_of, personal_client};
use super::profile_session::account_user_id_in;
use crate::context::CoreContext;
use crate::door::Refusal;

/// Ce que l'appareil dit de « Qui regarde ? » hors de l'ouverture.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerLaunchSetting {
    /// Le serveur dit que la famille a de quoi choisir (`pickerRequired`) : « Changer de
    /// profil » a un sens (avec deux tuiles au moins).
    pub picker_required: bool,
    /// L'administration permet « Qui regarde ? » à l'ouverture des ordinateurs ; sinon la
    /// ligne de Réglages le dit, sans interrupteur.
    pub allowed: bool,
    /// L'administration le fait proposer d'office (`launchAsk`) : la ligne de Réglages existe.
    pub asked: bool,
    /// Cet appareil le propose à la prochaine ouverture (l'interrupteur allumé).
    pub proposes: bool,
    /// Le profil retenu par « Ne plus proposer », s'il vaut encore.
    pub stay_profile_id: Option<String>,
}

pub(super) fn launch_setting(
    listing: &PickerListing,
    choice: PickerDeviceChoice,
    stay: Option<&PickerStay>,
    now: i64,
) -> PickerLaunchSetting {
    let stay_profile_id = stay
        .filter(|stay| {
            choice == PickerDeviceChoice::Stay && picker_stay_state(listing, stay, now) != PickerStayState::Stale
        })
        .map(|stay| stay.profile_id.clone());
    PickerLaunchSetting {
        picker_required: listing.picker_required == Some(true),
        allowed: launch_allowed(listing),
        asked: launch_asked_by_server(listing, None),
        proposes: device_proposes(listing, choice),
        stay_profile_id,
    }
}

/// L'interrupteur de Réglages › Famille : `stay` absent, l'appareil PROPOSE de nouveau « Qui
/// regarde ? » ; présent, il retient ce profil (celui en cours) et ne le propose plus.
pub async fn set_launch(context: &CoreContext, stay: Option<&PickerStay>) -> Result<PickerDeviceChoice, Refusal> {
    let keys = keys_of(context).await?;
    let client = personal_client(context, &keys)?;
    let server = client.access().server_url.clone();
    let account = account_user_id_in(&keys).unwrap_or_default();
    write_choice(context, &server, &account, stay).await?;
    Ok(if stay.is_some() {
        PickerDeviceChoice::Stay
    } else {
        PickerDeviceChoice::Ask
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing() -> PickerListing {
        let raw = serde_json::json!({
            "pickerRequired": true,
            "currentProfileId": "enfant",
            "profiles": [{ "userId": "enfant" }],
        });
        serde_json::from_value(raw).expect("liste lue")
    }

    #[test]
    fn ne_plus_proposer_se_lit_puis_se_rallume() {
        let stay = PickerStay {
            profile_id: "enfant".into(),
            has_pin: false,
        };
        let kept = launch_setting(&listing(), PickerDeviceChoice::Stay, Some(&stay), 0);
        assert!(kept.picker_required && !kept.proposes);
        assert_eq!(kept.stay_profile_id.as_deref(), Some("enfant"));
        let asked = launch_setting(&listing(), PickerDeviceChoice::Ask, None, 0);
        assert!(asked.proposes && asked.stay_profile_id.is_none());
    }
}

//! Le lancement de « Qui regarde ? » et la session de profil par la PORTE.
//!
//! Les deux mémoires du mobile (stockage de l'app) sont lues et écrites par le
//! cœur. La session de profil, elle, reste en règles (les clés entrent, les
//! écritures sortent) : la session est le domaine du socle, à convenir avec lui.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::mobile::{
    MOBILE_PROFILE_LAUNCH_KEY, MOBILE_PROFILE_STAY_KEY, MobileProfilesGate, can_switch_mobile_profile,
    mobile_launch_asked, mobile_profile_launch, mobile_profiles_enabled, mobile_proposes_at_launch,
    mobile_stay_initial, mobile_stay_is_stale, read_mobile_launch_choice, read_mobile_stay, write_mobile_launch_choice,
    write_mobile_stay,
};
use super::picker::{PickerListing, PickerStay};
use super::picker_device::PickerDeviceChoice;
use super::picker_door::{PickOutcome, PickerProfilesView, pick_profile, picker_profiles};
use super::picker_launch::{
    HeldProfile, PickerLaunch, current_picker_profile, personal_picker_profile, picker_launch, show_picker_at_launch,
};
use super::profile_session::{
    AccountSession, KeyWrite, ProfileGrant, ProfileMarker, SessionKeys, account_escrowed_in, account_session_in,
    account_token_in, account_user_id_in, profile_marker_in,
};
use super::profile_session_write::{enter_profile, forget_profile_session, return_to_account};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HostError;

/// Rien ne peut être mis de côté (aucune session active), ou aucune réserve à reprendre.
pub const REFUSAL_PROFILE_SESSION: &str = "family_profile_session_unavailable";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilySessionIntent {
    /// `pickerLaunch` : au lancement du bureau ou du web, que montrer.
    PickerLaunch {
        listing: PickerListing,
        held: Option<HeldProfile>,
        stay: Option<PickerStay>,
    },
    /// Le mobile : sa porte, ses deux mémoires, et que montrer au démarrage.
    MobileLaunch {
        listing: PickerListing,
        held: Option<HeldProfile>,
        server_url: String,
        account_id: String,
        /// Le serveur déclare `family.launchPlatforms`.
        capable: bool,
        gate: MobileProfilesGate,
    },
    /// Retenir (ou oublier) le dernier profil choisi sur ce mobile.
    MobileSetStay {
        server_url: String,
        account_id: String,
        stay: Option<PickerStay>,
    },
    /// Le choix de l'appareil : proposer, ouvrir le dernier profil, ou jamais choisi.
    MobileSetChoice {
        server_url: String,
        account_id: String,
        choice: PickerDeviceChoice,
    },
    /// La session de profil telle que l'appareil la garde.
    ProfileSession { keys: SessionKeys },
    /// `enterProfile` : entrer dans le profil d'un autre.
    ProfileEnter {
        keys: SessionKeys,
        grant: ProfileGrant,
        #[serde(default)]
        escrowed: bool,
    },
    /// `returnToAccount` : revenir à la session personnelle mise de côté.
    ProfileReturn {
        keys: SessionKeys,
        #[serde(default)]
        restored_token: Option<String>,
    },
    /// `forgetProfileSession` : déconnexion, changement de serveur.
    ProfileForget,
    /// « Qui regarde ? » avec un serveur : la famille du compte (jeton personnel).
    PickerProfiles,
    /// La dernière famille gardée sur la machine (`picker_mirror`) : décider sans attendre.
    PickerProfilesKept,
    /// Choisir un profil et basculer la session (`pickProfile`, puis la relecture).
    PickProfile {
        profile_id: String,
        #[serde(default)]
        pin: Option<String>,
        #[serde(default)]
        device_name: Option<String>,
        /// « Ne plus proposer » coché (`true`) ou décoché (`false`) ; absent : rien ne change.
        #[serde(default)]
        stay: Option<bool>,
    },
    /// Réglages › Famille, « Demander qui regarde à l'ouverture » : `stay` absent, l'appareil
    /// propose de nouveau ; présent, il retient ce profil (`picker_setting`).
    PickerSetLaunch {
        #[serde(default)]
        stay: Option<PickerStay>,
    },
    /// Plus de réseau pendant la séance d'un PROFIL (`offlineSessionFallback`) : la session redevient
    /// celle du compte de l'appareil SANS serveur (la réserve `tentacle_account_session`), puis se
    /// relit. Faux : pas de séance de profil, ou le compte n'est pas restaurable.
    ProfileFallback,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerLaunchReading {
    pub launch: PickerLaunch,
    pub shows_at_launch: bool,
    /// Le profil du compte lui-même, et celui en cours d'après le serveur.
    pub personal_profile_id: Option<String>,
    pub current_profile_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MobileLaunchReading {
    /// « Qui regarde ? » existe sur ce mobile ; « Changer de profil » y a un sens.
    pub enabled: bool,
    pub can_switch: bool,
    /// L'administration le fait proposer d'office.
    pub asked: bool,
    pub launch: PickerLaunch,
    pub choice: PickerDeviceChoice,
    pub proposes_at_launch: bool,
    pub last_picked: Option<PickerStay>,
    /// Le dernier profil choisi ne vaut plus : à oublier.
    pub last_picked_stale: bool,
    /// La case « Ne plus proposer au démarrage », à l'arrivée sur l'écran.
    pub stay_initial: bool,
}

/// La session de profil d'un appareil.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileSessionReading {
    pub marker: ProfileMarker,
    pub account_escrowed: bool,
    pub account_session: Option<AccountSession>,
    pub account_token: Option<String>,
    pub account_user_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilySessionAnswer {
    PickerLaunch(PickerLaunchReading),
    MobileLaunch(Box<MobileLaunchReading>),
    /// Ce que l'appareil retient désormais.
    MobileSetStay(Option<PickerStay>),
    MobileSetChoice(PickerDeviceChoice),
    ProfileSession(Box<ProfileSessionReading>),
    ProfileEnter(Vec<KeyWrite>),
    ProfileReturn(Vec<KeyWrite>),
    ProfileForget(Vec<KeyWrite>),
    PickerProfiles(Box<PickerProfilesView>),
    PickerProfilesKept(Option<Box<PickerProfilesView>>),
    PickProfile(PickOutcome),
    PickerSetLaunch(PickerDeviceChoice),
    ProfileFallback(bool),
}

pub async fn handle_session(
    context: &CoreContext,
    intent: FamilySessionIntent,
) -> Result<FamilySessionAnswer, Refusal> {
    let now = context.now_ms();
    let kept = &context.services.store;
    let host = |error: HostError| Refusal(error.code());
    Ok(match intent {
        FamilySessionIntent::PickerLaunch { listing, held, stay } => {
            FamilySessionAnswer::PickerLaunch(PickerLaunchReading {
                launch: picker_launch(&listing, held.as_ref(), stay.as_ref(), now),
                shows_at_launch: show_picker_at_launch(&listing),
                personal_profile_id: personal_picker_profile(&listing).map(|profile| profile.user_id.clone()),
                current_profile_id: current_picker_profile(&listing).map(|profile| profile.user_id.clone()),
            })
        }
        FamilySessionIntent::MobileLaunch {
            listing,
            held,
            server_url,
            account_id,
            capable,
            gate,
        } => {
            let stored_stay = kept.get(MOBILE_PROFILE_STAY_KEY).await.map_err(host)?;
            let stored_choice = kept.get(MOBILE_PROFILE_LAUNCH_KEY).await.map_err(host)?;
            let choice = read_mobile_launch_choice(stored_choice.as_deref(), &server_url, &account_id);
            let last_picked = read_mobile_stay(stored_stay.as_deref(), &server_url, &account_id);
            let asked = mobile_launch_asked(&listing, capable);
            FamilySessionAnswer::MobileLaunch(Box::new(MobileLaunchReading {
                enabled: mobile_profiles_enabled(&gate),
                can_switch: can_switch_mobile_profile(&gate, listing.picker_required),
                asked,
                launch: mobile_profile_launch(&listing, held.as_ref(), choice, last_picked.as_ref(), now, asked),
                choice,
                proposes_at_launch: mobile_proposes_at_launch(choice),
                last_picked_stale: mobile_stay_is_stale(&listing, last_picked.as_ref(), now),
                stay_initial: mobile_stay_initial(&listing, choice, last_picked.as_ref(), now, asked),
                last_picked,
            }))
        }
        FamilySessionIntent::MobileSetStay {
            server_url,
            account_id,
            stay,
        } => {
            let stored = kept.get(MOBILE_PROFILE_STAY_KEY).await.map_err(host)?;
            let text = write_mobile_stay(stored.as_deref(), &server_url, &account_id, stay.as_ref());
            kept.set(MOBILE_PROFILE_STAY_KEY, &text).await.map_err(host)?;
            FamilySessionAnswer::MobileSetStay(stay)
        }
        FamilySessionIntent::MobileSetChoice {
            server_url,
            account_id,
            choice,
        } => {
            let stored = kept.get(MOBILE_PROFILE_LAUNCH_KEY).await.map_err(host)?;
            let text = write_mobile_launch_choice(stored.as_deref(), &server_url, &account_id, choice);
            kept.set(MOBILE_PROFILE_LAUNCH_KEY, &text).await.map_err(host)?;
            FamilySessionAnswer::MobileSetChoice(choice)
        }
        FamilySessionIntent::ProfileSession { keys } => {
            FamilySessionAnswer::ProfileSession(Box::new(ProfileSessionReading {
                marker: profile_marker_in(&keys),
                account_escrowed: account_escrowed_in(&keys),
                account_session: account_session_in(&keys),
                account_token: account_token_in(&keys),
                account_user_id: account_user_id_in(&keys),
            }))
        }
        FamilySessionIntent::ProfileEnter { keys, grant, escrowed } => FamilySessionAnswer::ProfileEnter(
            enter_profile(&keys, &grant, escrowed).ok_or(Refusal(REFUSAL_PROFILE_SESSION))?,
        ),
        FamilySessionIntent::ProfileReturn { keys, restored_token } => FamilySessionAnswer::ProfileReturn(
            return_to_account(&keys, restored_token.as_deref()).ok_or(Refusal(REFUSAL_PROFILE_SESSION))?,
        ),
        FamilySessionIntent::ProfileForget => FamilySessionAnswer::ProfileForget(forget_profile_session()),
        FamilySessionIntent::PickerProfiles => {
            FamilySessionAnswer::PickerProfiles(Box::new(picker_profiles(context).await?))
        }
        FamilySessionIntent::PickerProfilesKept => {
            FamilySessionAnswer::PickerProfilesKept(super::picker_mirror::kept_profiles(context).await?.map(Box::new))
        }
        FamilySessionIntent::PickProfile {
            profile_id,
            pin,
            device_name,
            stay,
        } => FamilySessionAnswer::PickProfile(
            pick_profile(context, &profile_id, pin.as_deref(), device_name.as_deref(), stay).await?,
        ),
        FamilySessionIntent::PickerSetLaunch { stay } => {
            FamilySessionAnswer::PickerSetLaunch(super::picker_setting::set_launch(context, stay.as_ref()).await?)
        }
        FamilySessionIntent::ProfileFallback => {
            FamilySessionAnswer::ProfileFallback(super::picker_door::fall_back_to_account(context).await?)
        }
    })
}

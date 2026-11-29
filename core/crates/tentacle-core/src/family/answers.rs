//! Les réponses de la porte propres à la Famille : ce qu'une intention rend
//! quand la règle d'origine rendait plusieurs valeurs, ou des constantes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::{FAMILY_CONTRACT_VERSION, FAMILY_PROFILE_COLORS};
use super::limits::*;
use super::parental_age::{ParentalAgeChoice, ParentalAgeCurrent, ParentalAgeSlot};
use super::parental_libraries::{ParentalLibrariesCount, ParentalLibrariesToggle, ParentalLibraryRow};
use super::picker::{
    FAMILY_PICKER_DEVICE_NAME_MAX, FAMILY_PICKER_PLATFORMS, FamilyDesktopLaunchPolicy, PickerStayState,
};
use super::pin_entry::{PIN_DIGITS, PinEntry};
use super::profile_refusal::ProfileRefusal;
use super::protocol::FamilyErrorBody;

/// Les bornes et les listes fermées du contrat de la Famille.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyLimits {
    pub contract_version: u32,
    #[ts(type = "number")]
    pub max_profiles: i64,
    #[ts(type = "number")]
    pub max_guests: i64,
    #[ts(type = "number")]
    pub invitation_ttl_ms: i64,
    #[ts(type = "number")]
    pub decline_cooldown_ms: i64,
    pub invites_per_day: usize,
    #[ts(type = "number")]
    pub max_pending_per_invitee: i64,
    pub guests_per_day: usize,
    #[ts(type = "number")]
    pub snooze_ms: i64,
    pub pin_length: usize,
    #[ts(type = "number")]
    pub pin_max_failures: i64,
    #[ts(type = "Array<number>")]
    pub pin_lock_steps_ms: [i64; 4],
    #[ts(type = "number")]
    pub manage_unlock_ms: i64,
    pub guest_name_max: usize,
    #[ts(type = "number")]
    pub picker_min_profiles: i64,
    pub guest_photo_max_base64: usize,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub guest_photo_types: [&'static str; 3],
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub profile_colors: [&'static str; 8],
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub pin_digits: [&'static str; 10],
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub picker_platforms: [&'static str; 3],
    pub picker_device_name_max: usize,
}

pub fn family_limits() -> FamilyLimits {
    FamilyLimits {
        contract_version: FAMILY_CONTRACT_VERSION,
        max_profiles: FAMILY_MAX_PROFILES,
        max_guests: FAMILY_MAX_GUESTS,
        invitation_ttl_ms: FAMILY_INVITATION_TTL_MS,
        decline_cooldown_ms: FAMILY_DECLINE_COOLDOWN_MS,
        invites_per_day: FAMILY_INVITES_PER_DAY,
        max_pending_per_invitee: FAMILY_MAX_PENDING_PER_INVITEE,
        guests_per_day: FAMILY_GUESTS_PER_DAY,
        snooze_ms: FAMILY_SNOOZE_MS,
        pin_length: FAMILY_PIN_LENGTH,
        pin_max_failures: FAMILY_PIN_MAX_FAILURES,
        pin_lock_steps_ms: FAMILY_PIN_LOCK_STEPS_MS,
        manage_unlock_ms: FAMILY_MANAGE_UNLOCK_MS,
        guest_name_max: FAMILY_GUEST_NAME_MAX,
        picker_min_profiles: FAMILY_PICKER_MIN_PROFILES,
        guest_photo_max_base64: FAMILY_GUEST_PHOTO_MAX_BASE64,
        guest_photo_types: FAMILY_GUEST_PHOTO_TYPES,
        profile_colors: FAMILY_PROFILE_COLORS,
        pin_digits: PIN_DIGITS,
        picker_platforms: FAMILY_PICKER_PLATFORMS,
        picker_device_name_max: FAMILY_PICKER_DEVICE_NAME_MAX,
    }
}

/// Un refus lu, et s'il oblige à relire « Qui regarde ? ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RefusalReading {
    pub refusal: ProfileRefusal,
    pub reloads_profiles: bool,
}

/// Un refus de la Famille, et la clé i18n qui le dit (`family:errors.<code>`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyErrorReading {
    pub error: FamilyErrorBody,
    pub key: String,
}

/// L'état d'un blocage du pavé : rouvert (`lapsed`), ou le temps qui reste.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinLockReading {
    pub lapsed: Option<PinEntry>,
    #[ts(type = "number | null")]
    pub remaining_ms: Option<i64>,
}

/// Une route prête à appeler : sa méthode, son chemin, qui peut l'appeler.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyRouteCall {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub method: crate::wire::FixedStr,
    pub path: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub callers: &'static [&'static str],
}

/// Ce que vaut le profil retenu par l'appareil.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerStayReading {
    /// Rien : l'appareil ne retient aucun profil.
    pub state: Option<PickerStayState>,
    pub overrides_picker: bool,
    pub checked: bool,
}

/// Ce que fait CET appareil de « Qui regarde ? » à l'ouverture.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerDeviceReading {
    pub policy: FamilyDesktopLaunchPolicy,
    pub allowed: bool,
    pub asked_by_server: bool,
    pub proposes: bool,
    pub at_launch: bool,
    pub stay_initial: bool,
}

/// Le contrôle parental simplifié d'un profil.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ParentalAgeReading {
    /// Les paliers que la table de Jellyfin permet, puis « Sans limite ».
    pub choices: Vec<ParentalAgeChoice>,
    pub current: ParentalAgeCurrent,
    /// Les pastilles, dans l'ordre de l'échelle.
    pub slots: Vec<ParentalAgeSlot>,
    /// Par palier : le plafond est-il plus strict ?
    pub capped: Vec<bool>,
    pub current_capped: bool,
}

/// Les bibliothèques permises à un profil, et l'effet de la case basculée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalLibrariesReading {
    pub rows: Vec<ParentalLibraryRow>,
    pub count: Option<ParentalLibrariesCount>,
    /// Rien : aucune case n'a été basculée.
    pub toggled: Option<ParentalLibrariesToggle>,
}

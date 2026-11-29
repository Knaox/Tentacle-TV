//! « Qui regarde ? » hors des TV — ce que les règles lisent du contrat du
//! bureau, du web et du mobile. Pendant de `familyPickerContract.ts`,
//! `familyPickerStay.ts` et `familyPickerDevice.ts`.
//!
//! Une liste (`PickerListing`) ne garde ici que les champs que les règles
//! lisent ; le reste de `PickerProfilesDto` traverse sans que le cœur y touche.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::iso_date::js_date_parse;

/// Les plateformes où « Qui regarde ? » existe hors des TV — liste FERMÉE.
pub const FAMILY_PICKER_PLATFORMS: [&str; 3] = ["desktop", "mobile", "web"];
/// Les plateformes de l'ANCIENNE préférence du compte — liste FERMÉE.
pub const FAMILY_PICKER_PREFERENCE_PLATFORMS: [&str; 1] = ["desktop"];
/// Les plateformes que l'administration règle — liste FERMÉE.
pub const FAMILY_LAUNCH_PLATFORMS: [&str; 2] = ["desktop", "tv"];
/// Les plateformes de la forme simple (`family.launchPlatforms`), dans l'ordre de l'administration.
pub const FAMILY_LAUNCH_ASK_PLATFORMS: [&str; 4] = ["desktop", "web", "mobile", "tv"];
/// Le nom d'appareil qu'un client peut donner (tableau de bord de Jellyfin).
pub const FAMILY_PICKER_DEVICE_NAME_MAX: usize = 64;

pub fn is_picker_platform(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|platform| FAMILY_PICKER_PLATFORMS.contains(&platform))
}

/// `off` : coupé pour tous ; `choice` : chaque appareil en décide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyLaunchMode {
    Off,
    Choice,
}

/// Le bureau : `default_on`, ce que fait un ordinateur qui n'a jamais choisi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyDesktopLaunchPolicy {
    pub mode: FamilyLaunchMode,
    pub default_on: bool,
}

/// Les cases de la forme simple, une par plateforme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct FamilyLaunchPlatforms {
    pub desktop: bool,
    pub web: bool,
    pub mobile: bool,
    pub tv: bool,
}

/// La forme simple de la politique d'ouverture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct FamilyLaunchSettings {
    pub enabled: bool,
    pub platforms: FamilyLaunchPlatforms,
}

/// La question est-elle proposée d'office sur cette plateforme ? Une
/// plateforme inconnue : non.
pub fn launch_asked_on(settings: &FamilyLaunchSettings, platform: &str) -> bool {
    let checked = match platform {
        "desktop" => settings.platforms.desktop,
        "web" => settings.platforms.web,
        "mobile" => settings.platforms.mobile,
        "tv" => settings.platforms.tv,
        _ => false,
    };
    settings.enabled && checked
}

/// Ce que les règles lisent d'un profil de « Qui regarde ? ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerProfileState {
    pub user_id: String,
    /// Absent (une liste réduite à ses couleurs) : non.
    #[serde(default)]
    pub has_pin: bool,
    /// Trop d'essais ratés : bloqué jusqu'à (ISO).
    #[serde(default)]
    pub locked_until: Option<String>,
    /// Le profil du COMPTE de la session personnelle. Absent : non.
    #[serde(default)]
    #[ts(optional)]
    pub personal: Option<bool>,
    /// Sa couleur (un nom de jeton).
    #[serde(default)]
    #[ts(optional)]
    pub color: Option<String>,
}

/// Le compte de la session personnelle (`PickerProfilesDto.account`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerAccount {
    pub user_id: String,
}

/// Ce que les règles lisent de `PickerProfilesDto`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PickerListing {
    pub profiles: Vec<PickerProfileState>,
    #[ts(optional)]
    pub current_profile_id: Option<String>,
    #[ts(optional)]
    pub at_launch: Option<bool>,
    /// Vrai dès deux profils : sinon « Qui regarde ? » est sans objet.
    #[ts(optional)]
    pub picker_required: Option<bool>,
    #[ts(optional)]
    pub account: Option<PickerAccount>,
    /// Le cadre de l'administration ; absent : serveur d'avant.
    #[ts(optional)]
    pub launch_policy: Option<FamilyDesktopLaunchPolicy>,
    /// 1.31.1 : proposé D'OFFICE à l'ouverture ; absent : serveur d'avant.
    #[ts(optional)]
    pub launch_ask: Option<bool>,
}

/// Le profil retenu par CET appareil, et s'il avait un code quand on l'a choisi.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerStay {
    pub profile_id: String,
    pub has_pin: bool,
}

/// `valid` : le profil retenu peut s'ouvrir seul ; `locked` : bloqué par trop
/// d'essais — le choix gardé ; `stale` : disparu, ou son code a changé d'état.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PickerStayState {
    Valid,
    Locked,
    Stale,
}

pub fn picker_stay_state(listing: &PickerListing, stay: &PickerStay, now: i64) -> PickerStayState {
    let Some(profile) = listing
        .profiles
        .iter()
        .find(|candidate| candidate.user_id == stay.profile_id)
    else {
        return PickerStayState::Stale;
    };
    if profile.has_pin != stay.has_pin {
        return PickerStayState::Stale;
    }
    let locked = profile
        .locked_until
        .as_deref()
        .and_then(js_date_parse)
        .is_some_and(|at| at > now);
    if locked {
        PickerStayState::Locked
    } else {
        PickerStayState::Valid
    }
}

/// Le profil retenu peut-il s'ouvrir seul à l'ouverture ? Seulement si c'est
/// LE profil en cours sur l'appareil d'après le serveur.
pub fn stay_overrides_picker(listing: &PickerListing, stay: Option<&PickerStay>, now: i64) -> bool {
    stay.is_some_and(|stay| {
        Some(stay.profile_id.as_str()) == listing.current_profile_id.as_deref()
            && picker_stay_state(listing, stay, now) == PickerStayState::Valid
    })
}

/// La case à l'arrivée sur « Qui regarde ? » : cochée si l'appareil retient
/// encore un profil de la famille.
pub fn picker_stay_checked(listing: &PickerListing, stay: Option<&PickerStay>, now: i64) -> bool {
    stay.is_some_and(|stay| picker_stay_state(listing, stay, now) != PickerStayState::Stale)
}

/// Ce que l'appareil retient d'un profil choisi, case cochée.
pub fn picker_stay_of(profile: &PickerProfileState) -> PickerStay {
    PickerStay {
        profile_id: profile.user_id.clone(),
        has_pin: profile.has_pin,
    }
}

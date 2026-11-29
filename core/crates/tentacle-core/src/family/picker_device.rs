//! « Qui regarde ? » à l'ouverture se décide par APPAREIL (serveur 1.30.0,
//! `family.pickerPolicy`) : chaque ordinateur garde SON choix, dans le cadre
//! que l'administration lui donne. Pendant de `familyPickerDevice.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::picker::{
    FamilyDesktopLaunchPolicy, FamilyLaunchMode, PickerListing, PickerStay, PickerStayState, picker_stay_state,
};

/// `unset` : jamais choisi — le défaut de l'administration ; `ask` : cet
/// ordinateur propose « Qui regarde ? » ; `stay` : il ne le propose plus, et
/// ouvre le profil retenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PickerDeviceChoice {
    Unset,
    Ask,
    Stay,
}

/// Un serveur d'avant la 1.30.0 ne dit rien : permis, activé par défaut.
const LEGACY_POLICY: FamilyDesktopLaunchPolicy = FamilyDesktopLaunchPolicy {
    mode: FamilyLaunchMode::Choice,
    default_on: true,
};

pub fn desktop_launch_policy(listing: &PickerListing) -> FamilyDesktopLaunchPolicy {
    listing.launch_policy.unwrap_or(LEGACY_POLICY)
}

/// L'administration permet-elle « Qui regarde ? » à l'ouverture des ordinateurs ?
pub fn launch_allowed(listing: &PickerListing) -> bool {
    desktop_launch_policy(listing).mode != FamilyLaunchMode::Off
}

/// L'administration fait-elle proposer « Qui regarde ? » D'OFFICE à l'ouverture
/// de cette plateforme (`launchAsk`, 1.31.1) ? Un serveur d'avant ne le dit
/// pas : le comportement d'avant de la plateforme (`legacy`).
pub fn launch_asked_by_server(listing: &PickerListing, legacy: Option<bool>) -> bool {
    listing.launch_ask.or(legacy).unwrap_or_else(|| launch_allowed(listing))
}

/// Cet ordinateur PROPOSE-t-il « Qui regarde ? » à l'ouverture ?
pub fn device_proposes(listing: &PickerListing, choice: PickerDeviceChoice) -> bool {
    if !launch_allowed(listing) || choice == PickerDeviceChoice::Stay {
        return false;
    }
    choice == PickerDeviceChoice::Ask || desktop_launch_policy(listing).default_on
}

/// `atLaunch` tel que la porte, le sélecteur et le réglage le lisent : la règle
/// de CET ordinateur — vrai s'il propose, ou s'il retient un profil ; faux
/// s'il est coupé, ou jamais choisi sous un défaut désactivé.
pub fn device_at_launch(listing: &PickerListing, choice: PickerDeviceChoice) -> bool {
    launch_allowed(listing) && (choice == PickerDeviceChoice::Stay || device_proposes(listing, choice))
}

/// La case « Ne plus proposer à la prochaine ouverture » à l'arrivée sur « Qui
/// regarde ? » : cochée si cet ordinateur ne propose déjà plus.
pub fn picker_stay_initial(
    listing: &PickerListing,
    choice: PickerDeviceChoice,
    stay: Option<&PickerStay>,
    now: i64,
) -> bool {
    if choice == PickerDeviceChoice::Stay
        && stay.is_some_and(|stay| picker_stay_state(listing, stay, now) != PickerStayState::Stale)
    {
        return true;
    }
    let asked = if choice == PickerDeviceChoice::Stay {
        PickerDeviceChoice::Unset
    } else {
        choice
    };
    !device_proposes(listing, asked)
}

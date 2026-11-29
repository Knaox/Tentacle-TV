//! La Famille — les RÔLES et les DROITS DE CRÉATION (serveur 1.30.0). Pendant
//! de `familyRoles.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::contract::{FamilyCreationAllowed, FamilySwitches};
use super::parental::GuestParentalControls;

/// `inherit` : le défaut de l'administration ; `allow` / `deny` : réglé pour CE compte.
pub const FAMILY_CREATION_RIGHT_VALUES: [&str; 3] = ["inherit", "allow", "deny"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyCreationRightValue {
    #[default]
    Inherit,
    Allow,
    Deny,
}

/// Le réglage d'un compte, par l'administration.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCreationRights {
    pub create_family: FamilyCreationRightValue,
    pub create_guests: FamilyCreationRightValue,
    /// 1.30.0 (`family.guestRequestsAdmin`) ; absent : `inherit`.
    #[serde(default)]
    #[ts(optional)]
    pub grant_guest_requests: Option<FamilyCreationRightValue>,
}

/// Le défaut de l'administration, pour un compte `inherit`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCreationDefaults {
    pub create_family: bool,
    pub create_guests: bool,
    /// 1.30.0 ; absent : non.
    #[serde(default)]
    #[ts(optional)]
    pub grant_guest_requests: Option<bool>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCreationInput {
    pub rights: FamilyCreationRights,
    pub defaults: FamilyCreationDefaults,
    pub switches: FamilySwitches,
    pub is_administrator: bool,
    /// Une extension sait demander un titre ; absent : non.
    #[serde(default)]
    #[ts(optional)]
    pub request_extension: Option<bool>,
}

fn pick(value: FamilyCreationRightValue, fallback: bool) -> bool {
    match value {
        FamilyCreationRightValue::Allow => true,
        FamilyCreationRightValue::Deny => false,
        FamilyCreationRightValue::Inherit => fallback,
    }
}

/// La règle : les interrupteurs d'abord (coupés = personne), puis
/// l'administrateur Jellyfin (toujours), puis le réglage du compte, puis le défaut.
pub fn resolve_family_creation(input: &FamilyCreationInput) -> FamilyCreationAllowed {
    let FamilyCreationInput {
        rights,
        defaults,
        switches,
        is_administrator,
        request_extension,
    } = *input;
    let guests_on = switches.families && switches.guests;
    FamilyCreationAllowed {
        create_family: switches.families && (is_administrator || pick(rights.create_family, defaults.create_family)),
        create_guests: guests_on && (is_administrator || pick(rights.create_guests, defaults.create_guests)),
        grant_guest_requests: Some(
            guests_on
                && switches.guest_requests == Some(true)
                && request_extension == Some(true)
                && (is_administrator
                    || pick(
                        rights.grant_guest_requests.unwrap_or_default(),
                        defaults.grant_guest_requests == Some(true),
                    )),
        ),
    }
}

/// « Peut demander » d'un invité, tel qu'il VAUT.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GuestRequestState {
    pub request_titles: bool,
    /// Cochée sans le droit : SUSPENDUE — gardée, sans effet. Absent : non.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suspended: Option<bool>,
}

/// La case cochée (`stored`), et le compte qui l'a cochée qui le peut encore
/// (`granter_allowed`).
pub fn guest_request_state(stored: bool, granter_allowed: bool) -> GuestRequestState {
    GuestRequestState {
        request_titles: stored && granter_allowed,
        suspended: (stored && !granter_allowed).then_some(true),
    }
}

/// Un réglage lu d'ailleurs (base, corps) : une valeur connue, sinon `inherit`.
pub fn creation_right_value(value: &Value) -> FamilyCreationRightValue {
    match value.as_str() {
        Some("allow") => FamilyCreationRightValue::Allow,
        Some("deny") => FamilyCreationRightValue::Deny,
        _ => FamilyCreationRightValue::Inherit,
    }
}

/// Un contrôle qui ne restreint rien : vaut un retrait.
pub fn is_parental_none(controls: &GuestParentalControls) -> bool {
    controls.max_parental_rating.is_none()
        && controls.block_unrated_items.is_empty()
        && controls.blocked_tags.is_empty()
        && controls.access_schedules.is_empty()
}

/// Un membre peut-il recevoir un contrôle parental ? Ni le propriétaire, ni un
/// parent, ni un administrateur Jellyfin (inconnu : non).
pub fn is_restrictable_member(kind: &str, parent: Option<bool>, is_administrator: Option<bool>) -> bool {
    kind == "member" && parent != Some(true) && is_administrator == Some(false)
}

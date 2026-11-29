//! La vue d'ensemble de la Famille (`GET /api/family`) — ce que les règles
//! clientes en LISENT. Le reste de la réponse traverse sans que le cœur y
//! touche. ⚠️ Ces champs sont ceux du contrat du serveur : jamais renommés.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::contract::{
    FamilyCreationAllowed, FamilyGuestRights, FamilyMemberRights, FamilyProfileKind, FamilyRights, FamilyRole,
    FamilySwitches,
};
use crate::family::parental::{GuestParentalCeiling, GuestParentalControls};

/// Un champ ABSENT (rien) se distingue d'un champ `null` (`Some(None)`) : le
/// serveur ne rend le contrôle parental qu'à qui peut le régler.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyAccount {
    #[serde(default)]
    #[ts(optional)]
    pub can_own: Option<bool>,
    pub review_account: bool,
    pub personal_session: bool,
    /// Une session de profil qui gère, derrière SON code. Absent : non.
    #[serde(default)]
    #[ts(optional)]
    pub managing: Option<bool>,
    /// Ce que l'administration permet à ce compte de créer. Absent : serveur d'avant.
    #[serde(default)]
    #[ts(optional)]
    pub creation: Option<FamilyCreationAllowed>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyOwnerRef {
    pub user_id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyProfile {
    pub user_id: String,
    pub kind: FamilyProfileKind,
    #[serde(default)]
    #[ts(optional)]
    pub color: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub has_pin: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub image_tag: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub created_by: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub rights: Option<FamilyMemberRights>,
    #[serde(default)]
    #[ts(optional)]
    pub guest_rights: Option<FamilyGuestRights>,
    #[serde(default)]
    #[ts(optional)]
    pub parent: Option<bool>,
    /// Absent : ce compte ne peut pas régler ce profil ; `null` : aucun contrôle.
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<GuestParentalControls>", optional = nullable)]
    pub parental: Option<Option<GuestParentalControls>>,
    #[serde(default)]
    #[ts(optional)]
    pub parental_ceiling: Option<GuestParentalCeiling>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyView {
    pub role: FamilyRole,
    pub owner: FamilyOwnerRef,
    pub profiles: Vec<FamilyProfile>,
    #[serde(default)]
    #[ts(type = "Array<unknown>")]
    pub pending_invitations: Vec<Value>,
    pub rights: FamilyRights,
}

/// La forme v1 (`owned`), encore rendue tant que des clients l'attendent.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OwnedFamily {
    pub profiles: Vec<FamilyProfile>,
    #[serde(default)]
    #[ts(type = "Array<unknown>")]
    pub pending_invitations: Vec<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IncomingInvitation {
    pub id: String,
    pub created_at: String,
    pub expires_at: String,
    /// « Plus tard » : l'affiche ne revient pas avant (ISO).
    pub snoozed_until: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyOverview {
    pub account: FamilyAccount,
    pub switches: FamilySwitches,
    /// LA famille de ce compte ; rien s'il n'en a pas.
    pub family: Option<FamilyView>,
    #[serde(default)]
    #[ts(optional)]
    pub owned: Option<OwnedFamily>,
    #[serde(default)]
    pub incoming: Vec<IncomingInvitation>,
    /// Les limites EN VIGUEUR que dit le serveur (`maxProfiles` : celle de l'administration
    /// depuis `family.profilesLimit`) ; absentes, celles du contrat.
    #[serde(default)]
    #[ts(optional)]
    pub limits: Option<FamilyOverviewLimits>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyOverviewLimits {
    pub max_profiles: i64,
    pub max_guests: i64,
}

impl FamilyOverview {
    /// La limite de profils en vigueur : celle du serveur, sinon le plafond du contrat.
    pub fn max_profiles(&self) -> i64 {
        self.limits
            .map_or(crate::family::limits::FAMILY_MAX_PROFILES, |limits| limits.max_profiles)
    }
}

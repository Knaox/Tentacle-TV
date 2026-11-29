//! La place dans une famille, et ce qu'une TV en montre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::family::contract::{FamilyProfileKind, FamilySwitches};
use crate::family::limits::{FAMILY_MAX_GUESTS, FAMILY_MAX_PROFILES, FAMILY_PICKER_MIN_PROFILES};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct FamilyCounts {
    #[ts(type = "number")]
    pub members: i64,
    #[ts(type = "number")]
    pub guests: i64,
    /// Invitations en attente : elles réservent leur place.
    #[ts(type = "number")]
    pub pending_invitations: i64,
}

/// Ajouter un profil de cette sorte (invitation ou invité) : refusé pourquoi ?
pub fn capacity_error(kind: FamilyProfileKind, counts: &FamilyCounts) -> Option<&'static str> {
    capacity_error_within(kind, counts, FAMILY_MAX_PROFILES)
}

/// La même règle sous la limite EN VIGUEUR (`limits.maxProfiles` : celle de l'administration,
/// capacité `family.profilesLimit`) — `capacityError(kind, counts, maxProfiles)`.
pub fn capacity_error_within(
    kind: FamilyProfileKind,
    counts: &FamilyCounts,
    max_profiles: i64,
) -> Option<&'static str> {
    let taken = 1 + counts.members + counts.guests + counts.pending_invitations;
    if taken + 1 > max_profiles {
        return Some("family.full");
    }
    if kind == FamilyProfileKind::Guest && counts.guests + 1 > FAMILY_MAX_GUESTS {
        return Some("family.guests_full");
    }
    None
}

/// Accepter une invitation : sa place est déjà réservée — seuls comptent les
/// profils présents.
pub fn can_accept_invitation(counts: &FamilyCounts) -> bool {
    // `1 + membres + invités + 1 <= max` dans le TypeScript : la place de l'arrivant comprise.
    1 + counts.members + counts.guests < FAMILY_MAX_PROFILES
}

/// Ce que les interrupteurs laissent paraître sur une TV : le propriétaire
/// toujours, les membres si la Famille est active, les invités si les deux le sont.
pub fn is_profile_kind_allowed(kind: FamilyProfileKind, switches: &FamilySwitches) -> bool {
    match kind {
        FamilyProfileKind::Owner => true,
        _ if !switches.families => false,
        FamilyProfileKind::Member => true,
        FamilyProfileKind::Guest => switches.guests,
    }
}

/// « Qui regarde ? » dès deux profils.
pub fn is_picker_required(profile_count: i64) -> bool {
    profile_count >= FAMILY_PICKER_MIN_PROFILES
}

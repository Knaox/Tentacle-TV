//! La Famille v2 — les DROITS : pendant de `familyRights.ts`. Règles pures,
//! appliquées par le serveur et lisibles par les clients (aucune n'y est
//! jamais décidée à la place du serveur).
//!
//! `familyCandidates` est dans `candidates.rs` (son tri passe par l'hôte).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::{
    FamilyCreationAllowed, FamilyManageGuests, FamilyMemberRights, FamilyProfileKind, FamilyRights, FamilyRole,
    FamilySwitches,
};
use super::rules::fold_user_id;

/// Ce que la vue d'ensemble ajoute au rôle (1.30.0) ; absent : comme avant.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct FamilyRightsContext {
    /// Ce membre est PARENT (`family.roles`).
    #[ts(optional)]
    pub parent: Option<bool>,
    /// Ce que l'administration permet à ce compte de créer ; absent : tout.
    #[ts(optional)]
    pub creation: Option<FamilyCreationAllowed>,
}

fn rights(manage_members: bool, create_guests: bool, manage_guests: FamilyManageGuests, minors: bool) -> FamilyRights {
    FamilyRights {
        manage_members,
        create_guests,
        manage_guests,
        // Seul le propriétaire nomme un parent : c'est lui qui gère les membres.
        manage_roles: Some(manage_members),
        manage_minors: Some(minors),
    }
}

/// Ce que peut un compte dans sa famille. Le propriétaire gère les membres et
/// tous les invités ; un PARENT, tous les invités et les membres mineurs ; un
/// membre, les invités qu'il a créés — et en crée s'il en a le droit. Créer
/// exige la Famille et les invités allumés, et le droit de compte que donne
/// l'administration ; gérer ce qui existe, non. Sans rôle : rien.
pub fn family_rights_of(
    role: Option<FamilyRole>,
    member_rights: Option<&FamilyMemberRights>,
    switches: &FamilySwitches,
    context: &FamilyRightsContext,
) -> FamilyRights {
    let creation =
        switches.families && switches.guests && context.creation.map(|allowed| allowed.create_guests) != Some(false);
    match role {
        Some(FamilyRole::Owner) => rights(true, creation, FamilyManageGuests::All, true),
        Some(FamilyRole::Member) if context.parent == Some(true) => {
            rights(false, creation, FamilyManageGuests::All, true)
        }
        Some(FamilyRole::Member) => {
            let create_guests = creation && member_rights.is_some_and(|rights| rights.create_guests);
            rights(false, create_guests, FamilyManageGuests::Own, false)
        }
        None => rights(false, false, FamilyManageGuests::None, false),
    }
}

/// Supprimer cet invité, poser son PIN et sa photo : le propriétaire (et un
/// parent), tout invité de sa famille ; un membre, ceux qu'il a créés.
pub fn can_manage_guest(rights: &FamilyRights, created_by: Option<&str>, actor_user_id: &str) -> bool {
    match rights.manage_guests {
        FamilyManageGuests::All => true,
        FamilyManageGuests::Own => {
            created_by.is_some_and(|creator| fold_user_id(creator) == fold_user_id(actor_user_id))
        }
        FamilyManageGuests::None => false,
    }
}

/// Le profil visé par « Reproposer le code PIN et la photo ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PromptsResetTarget {
    pub user_id: String,
    pub kind: FamilyProfileKind,
    /// Un membre nommé parent.
    #[serde(default)]
    #[ts(optional)]
    pub parent: Option<bool>,
    /// Un invité : son créateur.
    pub created_by: Option<String>,
}

/// Reproposer à ce profil le code PIN et la photo de son premier passage
/// (1.30.0, `family.promptsReset`) : mêmes droits que son code ou sa photo.
/// Chacun pour lui-même (jamais un invité) ; le propriétaire pour tout profil ;
/// un parent pour les invités et les membres mineurs ; un membre pour les
/// invités qu'il a créés. Jamais le profil du propriétaire par un autre.
pub fn can_reset_prompts(rights: &FamilyRights, target: &PromptsResetTarget, actor_user_id: &str) -> bool {
    if fold_user_id(&target.user_id) == fold_user_id(actor_user_id) {
        return target.kind != FamilyProfileKind::Guest;
    }
    match target.kind {
        FamilyProfileKind::Guest => can_manage_guest(rights, target.created_by.as_deref(), actor_user_id),
        FamilyProfileKind::Owner => false,
        FamilyProfileKind::Member => {
            rights.manage_members || (rights.manage_minors == Some(true) && target.parent != Some(true))
        }
    }
}

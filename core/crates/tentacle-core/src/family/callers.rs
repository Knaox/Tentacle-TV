//! La Famille — quand une SESSION DE PROFIL gère la famille (serveur 1.30.0,
//! capacité `family.profileManage`). Pendant de `familyCallers.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::{FamilyManageGuests, FamilyRights};

/// Les appelants des routes de la Famille (`FAMILY_ROUTES.callers`), dans
/// l'ordre du contrat. Liste FERMÉE.
pub const FAMILY_CALLERS: [&str; 8] = [
    "personal",
    "ownerProfile",
    "memberProfile",
    "tvProfile",
    "desktopProfile",
    "tvPairing",
    "tvLegacy",
    "admin",
];

/// Ce qu'une session de profil gère, et ce qui lui manque pour gérer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileManage {
    /// Les droits du rôle, si le profil a un code PIN ; rien sinon.
    pub manage: Option<FamilyRights>,
    /// Le profil gérerait avec un code PIN : la TV ou le bureau le lui dit.
    pub needs_pin: bool,
}

/// Ces droits mènent-ils à un GESTE réel ? Le propriétaire, un parent, un
/// membre qui peut créer des invités : oui. Un membre qui ne gère que SES
/// invités : seulement s'il en a créé un (`own_guests`).
pub fn rights_reach_something(rights: &FamilyRights, own_guests: i64) -> bool {
    if rights.manage_members
        || rights.create_guests
        || rights.manage_guests == FamilyManageGuests::All
        || rights.manage_minors == Some(true)
    {
        return true;
    }
    rights.manage_guests == FamilyManageGuests::Own && own_guests > 0
}

/// Une session de profil gère avec les droits de son RÔLE — s'ils mènent à un
/// geste réel —, à une condition : son profil a un code PIN. Le code ouvre la
/// porte, jamais plus de droits. Sans code, rien — `needs_pin` le dit.
pub fn profile_manage(rights: Option<&FamilyRights>, has_pin: bool, own_guests: i64) -> ProfileManage {
    let Some(rights) = rights.filter(|rights| rights_reach_something(rights, own_guests)) else {
        return ProfileManage {
            manage: None,
            needs_pin: false,
        };
    };
    if has_pin {
        ProfileManage {
            manage: Some(*rights),
            needs_pin: false,
        }
    } else {
        ProfileManage {
            manage: None,
            needs_pin: true,
        }
    }
}

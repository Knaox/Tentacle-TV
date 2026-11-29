//! La Famille — le CONTRAT (v2) : les formes que les règles lisent et rendent.
//!
//! Pendant de `familyContract.ts` (shared, recopié octet pour octet dans le
//! backend). ⚠️ Ces champs traversent le réseau : ils ne se renomment jamais.
//! Un champ « absent » du TypeScript reste ABSENT ici (`skip_serializing_if`),
//! jamais `null` : un client livré distingue les deux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Version du contrat, rendue par `/api/config` et chaque réponse de la Famille.
pub const FAMILY_CONTRACT_VERSION: u32 = 2;

/// Les couleurs d'un profil — des NOMS de jetons, chaque client les peint.
pub const FAMILY_PROFILE_COLORS: [&str; 8] = ["violet", "pink", "blue", "teal", "green", "amber", "orange", "red"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyProfileKind {
    Owner,
    Member,
    Guest,
}

/// Le rôle d'un compte dans SA famille (il n'en a qu'une).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyRole {
    Owner,
    Member,
}

/// Les interrupteurs de l'administration. `guest_requests` absent : serveur d'avant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilySwitches {
    pub families: bool,
    pub guests: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub guest_requests: Option<bool>,
}

/// Les droits que le propriétaire donne à UN membre — tous COUPÉS par défaut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyMemberRights {
    pub create_guests: bool,
}

/// Les droits que le propriétaire donne à UN invité — COUPÉS par défaut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyGuestRights {
    pub request_titles: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suspended: Option<bool>,
}

/// Supprimer un invité et poser son PIN : tous, les siens, aucun.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyManageGuests {
    All,
    Own,
    None,
}

/// Ce que PEUT un compte dans sa famille, d'après son rôle. Le serveur le
/// revérifie à chaque geste ; un client s'en sert pour ne pas offrir un geste
/// voué au refus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyRights {
    pub manage_members: bool,
    pub create_guests: bool,
    pub manage_guests: FamilyManageGuests,
    /// 1.30.0 (`family.roles`) ; absent : non.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub manage_roles: Option<bool>,
    /// 1.30.0 (`family.memberParental`) ; absent : non.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub manage_minors: Option<bool>,
}

/// Ce qu'un compte peut créer MAINTENANT, tout compris (`familyRoles.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCreationAllowed {
    pub create_family: bool,
    pub create_guests: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub grant_guest_requests: Option<bool>,
}

//! Admin › Famille › « Familles du serveur » (serveur 1.50.0, capacité `family.adminFamilies`) —
//! pour les écrans sans TypeScript : l'administrateur compose une famille (les comptes, le
//! propriétaire, le rôle de chacun), la retouche ou la dissout. Le serveur décide de tout et
//! revérifie chaque geste ; ici : la lecture de ses réponses en vues typées, ce qu'une
//! composition doit tenir AVANT de partir (`compose_problem`), et les gestes par le NOM de leur
//! route (`FAMILY_ROUTES`, appelant `admin`). Aucune invitation : composée par l'administrateur,
//! une famille est acceptée — ses membres voient « Qui regarde ? » à leur connexion suivante.
//!
//! Module PUR (`admin_families_tests.rs`) ; les gestes : `admin_families_door.rs`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::rules::same_user_id;

/// La capacité qui ouvre l'écran (absente : ni section, ni appel).
pub const ADMIN_FAMILIES_CAPABILITY: &str = "family.adminFamilies";

/// La recherche des comptes part ce délai après la dernière frappe (celle de l'invitation, A26).
pub const ADMIN_CANDIDATES_SEARCH_DELAY_MS: u64 = 300;

/// Un rôle qu'on donne à un membre (le propriétaire se choisit à part).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AdminMemberRole {
    #[default]
    Member,
    Parent,
}

/// Un membre tel qu'on le compose (`AdminFamilyMemberInput`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminMemberDraft {
    pub user_id: String,
    #[serde(default)]
    pub role: AdminMemberRole,
    #[serde(default)]
    pub create_guests: bool,
}

/// Un profil d'une famille, tel que l'écran le montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminFamilyProfile {
    pub user_id: String,
    pub name: String,
    /// `owner`, `member` ou `guest`.
    pub kind: String,
    pub role: AdminMemberRole,
    pub create_guests: bool,
    pub has_pin: bool,
    /// Un invité : le nom de qui l'a créé.
    pub created_by_name: Option<String>,
}

/// Une famille du serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminFamilyCard {
    pub id: String,
    pub owner_id: String,
    pub owner_name: String,
    /// Le propriétaire en tête, puis les membres (jamais les invités).
    pub members: Vec<AdminFamilyProfile>,
    pub guests: Vec<AdminFamilyProfile>,
    pub pending_invitations: usize,
    /// Profils comptés contre la limite : propriétaire, membres, invités, invitations en attente.
    pub profiles: usize,
    /// Encore une place pour un compte (« Ajouter un compte »).
    pub has_room: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminFamiliesView {
    /// « Familles » allumé par l'administration (sinon : composer est refusé, l'écran le dit).
    pub enabled: bool,
    /// Les profils d'une famille, au plus (propriétaire compris).
    pub max_profiles: usize,
    pub families: Vec<AdminFamilyCard>,
}

/// Un compte qu'on peut placer — ou qui est déjà pris (`family`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminFamilyCandidate {
    pub user_id: String,
    pub name: String,
    pub is_administrator: bool,
    /// Déjà dans une famille : son rôle (`owner`, `member`) et le nom du propriétaire.
    pub family_role: Option<String>,
    pub family_owner_name: Option<String>,
}

impl AdminFamilyCandidate {
    /// Libre : on peut le cocher.
    pub fn free(&self) -> bool {
        self.family_role.is_none()
    }
}

/// Ce qui empêche une composition de partir (une clé de l'espace `familyAdmin`), ou rien.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ComposeProblem {
    /// Aucun compte coché.
    Empty,
    /// Personne n'est désigné propriétaire (`pickOwner`).
    PickOwner,
    /// Plus de profils que la limite (`tooMany`).
    TooMany,
    /// Un compte deux fois, ou le propriétaire répété parmi les membres.
    Duplicate,
}

/// Une composition (propriétaire + membres) tient-elle ? `max_profiles` : la limite en vigueur.
pub fn compose_problem(
    owner: Option<&str>,
    members: &[AdminMemberDraft],
    max_profiles: usize,
) -> Option<ComposeProblem> {
    let Some(owner) = owner.filter(|owner| !owner.is_empty()) else {
        return Some(if members.is_empty() {
            ComposeProblem::Empty
        } else {
            ComposeProblem::PickOwner
        });
    };
    let mut seen: HashSet<String> = HashSet::from([owner.to_ascii_lowercase().replace('-', "")]);
    if members
        .iter()
        .any(|member| !seen.insert(member.user_id.to_ascii_lowercase().replace('-', "")))
    {
        return Some(ComposeProblem::Duplicate);
    }
    (members.len() + 1 > max_profiles).then_some(ComposeProblem::TooMany)
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn profile_of(value: &Value) -> AdminFamilyProfile {
    AdminFamilyProfile {
        user_id: text(value, "userId"),
        name: text(value, "name"),
        kind: text(value, "kind"),
        role: if value.get("parent") == Some(&Value::Bool(true)) {
            AdminMemberRole::Parent
        } else {
            AdminMemberRole::Member
        },
        create_guests: value["rights"]["createGuests"] == Value::Bool(true),
        has_pin: value.get("hasPin") == Some(&Value::Bool(true)),
        created_by_name: value.get("createdByName").and_then(Value::as_str).map(str::to_owned),
    }
}

/// La réponse de `adminFamilies` (`AdminFamiliesDto`), en vue. Règle PURE.
pub fn families_view(raw: &Value) -> AdminFamiliesView {
    let max_profiles = raw["limits"]["maxProfiles"]
        .as_u64()
        .and_then(|max| usize::try_from(max).ok())
        .unwrap_or(usize::try_from(super::limits::FAMILY_MAX_PROFILES).unwrap_or(6));
    let families = raw["families"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|family| {
            let profiles: Vec<AdminFamilyProfile> = family["profiles"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .map(profile_of)
                .collect();
            let owner_id = text(&family["owner"], "userId");
            let (guests, mut members): (Vec<_>, Vec<_>) =
                profiles.into_iter().partition(|profile| profile.kind == "guest");
            // Le propriétaire en tête, quel que soit l'ordre rendu.
            members.sort_by_key(|profile| !same_user_id(&profile.user_id, &owner_id));
            let pending = family["pendingInvitations"].as_array().map_or(0, Vec::len);
            let counted = members.len() + guests.len() + pending;
            AdminFamilyCard {
                id: text(family, "id"),
                owner_name: text(&family["owner"], "name"),
                owner_id,
                members,
                guests,
                pending_invitations: pending,
                profiles: counted,
                has_room: counted < max_profiles,
            }
        })
        .collect();
    AdminFamiliesView {
        enabled: raw["switches"]["families"] != Value::Bool(false),
        max_profiles,
        families,
    }
}

/// La réponse de `adminFamilyCandidates`, en vue. Règle PURE.
pub fn candidates_of(raw: &Value) -> Vec<AdminFamilyCandidate> {
    raw.as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|candidate| {
            let family = candidate.get("family").filter(|family| !family.is_null());
            AdminFamilyCandidate {
                user_id: text(candidate, "userId"),
                name: text(candidate, "name"),
                is_administrator: candidate.get("isAdministrator") == Some(&Value::Bool(true)),
                family_role: family.map(|family| text(family, "role")),
                family_owner_name: family.map(|family| text(family, "ownerName")),
            }
        })
        .collect()
}

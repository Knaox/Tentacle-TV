//! Le DOCUMENT de la Famille sans serveur — `docs/FAMILLE-DIRECT.md`.
//!
//! - `tentacle.family` : dans les préférences d'affichage Jellyfin du
//!   PROPRIÉTAIRE (la composition, les rôles, les droits) ;
//! - `tentacle.family-link` : dans celles de chaque personne de la famille
//!   (« je fais partie de la famille de X », et une copie de la composition).
//!
//! Règles PURES : lecture tolérante (une entrée abîmée est sautée, jamais une
//! erreur), et chaque geste rend le document suivant. Aucun secret n'y vit :
//! ni jeton, ni mot de passe, ni code PIN (`tentacle.pin` est à part, dans les
//! préférences de chaque profil).
//!
//! ⚠️ Ces noms traversent Jellyfin : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::contract::{FAMILY_PROFILE_COLORS, FamilyMemberRights, FamilyProfileKind};
use crate::family::rules::{FamilyCounts, default_profile_color, fold_user_id, same_user_id};

/// Le nom du document de la famille (`CustomPrefs["tentacle.family"]`).
pub const FAMILY_DOCUMENT: &str = "family";
/// Le nom du lien d'une personne à sa famille.
pub const FAMILY_LINK_DOCUMENT: &str = "family-link";
/// La version des deux documents.
pub const DIRECT_FAMILY_VERSION: u32 = 1;

/// Une personne de la famille.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyPerson")]
pub struct Person {
    pub user_id: String,
    pub name: String,
    #[serde(default)]
    pub image_tag: Option<String>,
    /// Entrée dans la famille (ms UTC).
    #[serde(default)]
    pub since: i64,
    /// Sa couleur, choisie à la création d'un invité (un nom de jeton du contrat) ; absente : celle de son identifiant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub color: Option<String>,
}

impl Person {
    /// La couleur montrée : la sienne si c'est un jeton du contrat, sinon celle que donne son identifiant.
    pub fn shown_color(&self) -> &'static str {
        FAMILY_PROFILE_COLORS
            .iter()
            .copied()
            .find(|color| self.color.as_deref() == Some(*color))
            .unwrap_or_else(|| default_profile_color(&self.user_id))
    }
}

/// Un membre : son rôle et les droits que le propriétaire lui donne.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyMember")]
pub struct Member {
    #[serde(flatten)]
    pub person: Person,
    /// Parent : gère les invités comme le propriétaire.
    #[serde(default)]
    pub parent: bool,
    #[serde(default)]
    pub rights: FamilyMemberRights,
}

/// Un invité : un compte Jellyfin caché, et qui l'a créé.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyGuest")]
pub struct Guest {
    #[serde(flatten)]
    pub person: Person,
    pub created_by: String,
    /// Son nom de compte chez Jellyfin (« Lea - invite de Damien ») : il sert à s'y connecter.
    pub account_name: String,
}

/// La famille, telle que le propriétaire la garde chez Jellyfin.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyDocument")]
pub struct FamilyDocument {
    pub v: u32,
    /// L'`Id` du Jellyfin (`/System/Info/Public`).
    pub server_id: String,
    pub owner: Person,
    #[serde(default)]
    pub members: Vec<Member>,
    #[serde(default)]
    pub guests: Vec<Guest>,
    /// Chaque écriture l'avance de 1 : la copie la plus récente se reconnaît.
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub updated_at: i64,
}

/// Le lien d'une personne à sa famille, gardé dans SES préférences.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyLink")]
pub struct FamilyLink {
    pub v: u32,
    pub server_id: String,
    pub owner_id: String,
    pub owner_name: String,
    pub kind: FamilyProfileKind,
    #[serde(default)]
    pub since: i64,
    /// La dernière composition connue de cette personne (sans aucun secret).
    #[serde(default)]
    pub snapshot: Option<FamilyDocument>,
}

fn usable_person(person: &Person) -> bool {
    !person.user_id.is_empty() && !person.name.trim().is_empty()
}

/// Lit le document de la famille. Absent, d'une autre version, sans
/// propriétaire : rien. Une entrée abîmée ou en double est sautée ; une
/// personne ne figure qu'une fois (le propriétaire d'abord, puis les membres).
pub fn read_family(raw: Option<&Value>) -> Option<FamilyDocument> {
    let raw = raw?;
    if raw.get("v").and_then(Value::as_u64) != Some(u64::from(DIRECT_FAMILY_VERSION)) {
        return None;
    }
    let owner: Person = serde_json::from_value(raw.get("owner")?.clone()).ok()?;
    let server_id = raw.get("serverId")?.as_str()?.to_owned();
    if !usable_person(&owner) || server_id.is_empty() {
        return None;
    }
    let mut seen = vec![fold_user_id(&owner.user_id)];
    let mut fresh = |user_id: &str| {
        let folded = fold_user_id(user_id);
        let new = !seen.contains(&folded);
        seen.push(folded);
        new
    };
    let entries = |field: &str| raw.get(field).and_then(Value::as_array).cloned().unwrap_or_default();
    let members: Vec<Member> = entries("members")
        .into_iter()
        .filter_map(|entry| serde_json::from_value::<Member>(entry).ok())
        .filter(|member| usable_person(&member.person) && fresh(&member.person.user_id))
        .collect();
    let guests: Vec<Guest> = entries("guests")
        .into_iter()
        .filter_map(|entry| serde_json::from_value::<Guest>(entry).ok())
        .filter(|guest| usable_person(&guest.person) && !guest.account_name.is_empty() && fresh(&guest.person.user_id))
        .collect();
    Some(FamilyDocument {
        v: DIRECT_FAMILY_VERSION,
        server_id,
        owner,
        members,
        guests,
        revision: raw.get("revision").and_then(Value::as_u64).unwrap_or(0),
        updated_at: raw.get("updatedAt").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// Lit le lien d'une personne. Absent, abîmé, d'une autre version : rien.
pub fn read_link(raw: Option<&Value>) -> Option<FamilyLink> {
    let raw = raw?;
    if raw.get("v").and_then(Value::as_u64) != Some(u64::from(DIRECT_FAMILY_VERSION)) {
        return None;
    }
    let mut link: FamilyLink = serde_json::from_value(raw.clone()).ok()?;
    if link.owner_id.is_empty() || link.server_id.is_empty() {
        return None;
    }
    link.snapshot = link
        .snapshot
        .and_then(|snapshot| read_family(serde_json::to_value(snapshot).ok().as_ref()));
    Some(link)
}

impl FamilyDocument {
    /// Une famille neuve : le propriétaire seul.
    pub fn founded(server_id: &str, owner: Person, now: i64) -> Self {
        Self {
            v: DIRECT_FAMILY_VERSION,
            server_id: server_id.to_owned(),
            owner,
            members: Vec::new(),
            guests: Vec::new(),
            revision: 1,
            updated_at: now,
        }
    }

    /// La place d'un compte dans cette famille.
    pub fn kind_of(&self, user_id: &str) -> Option<FamilyProfileKind> {
        if same_user_id(&self.owner.user_id, user_id) {
            return Some(FamilyProfileKind::Owner);
        }
        if self.member(user_id).is_some() {
            return Some(FamilyProfileKind::Member);
        }
        self.guest(user_id).map(|_| FamilyProfileKind::Guest)
    }

    pub fn member(&self, user_id: &str) -> Option<&Member> {
        self.members
            .iter()
            .find(|member| same_user_id(&member.person.user_id, user_id))
    }

    pub fn guest(&self, user_id: &str) -> Option<&Guest> {
        self.guests
            .iter()
            .find(|guest| same_user_id(&guest.person.user_id, user_id))
    }

    /// Ce qui compte pour les limites (6 profils, 3 invités). Pas d'invitation en attente sans serveur.
    pub fn counts(&self) -> FamilyCounts {
        FamilyCounts {
            members: i64::try_from(self.members.len()).unwrap_or(i64::MAX),
            guests: i64::try_from(self.guests.len()).unwrap_or(i64::MAX),
            pending_invitations: 0,
        }
    }

    /// Toutes les personnes, dans l'ordre de la famille : propriétaire, membres, invités.
    pub fn people(&self) -> Vec<(FamilyProfileKind, &Person)> {
        let mut people = vec![(FamilyProfileKind::Owner, &self.owner)];
        people.extend(
            self.members
                .iter()
                .map(|member| (FamilyProfileKind::Member, &member.person)),
        );
        people.extend(
            self.guests
                .iter()
                .map(|guest| (FamilyProfileKind::Guest, &guest.person)),
        );
        people
    }

    /// Le document suivant d'un geste : révision avancée, date posée.
    pub fn touched(mut self, now: i64) -> Self {
        self.revision += 1;
        self.updated_at = now;
        self
    }

    /// Le lien que garde une personne de cette famille (sa copie comprise).
    pub fn link_for(&self, kind: FamilyProfileKind, since: i64) -> FamilyLink {
        FamilyLink {
            v: DIRECT_FAMILY_VERSION,
            server_id: self.server_id.clone(),
            owner_id: self.owner.user_id.clone(),
            owner_name: self.owner.name.clone(),
            kind,
            since,
            snapshot: Some(self.clone()),
        }
    }
}

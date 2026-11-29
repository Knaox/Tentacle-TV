//! Ce que Réglages › Famille montre SANS serveur — le modèle que les écrans
//! (mobile, TV, bureau) affichent tel quel. Règle PURE : ce que l'appareil sait
//! de la famille (`locate`) entre, la vue sort.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::document::FamilyDocument;
use super::locate::FamilySource;
use super::sheet::{SheetGesture, SheetInput, sheet_gestures};
use crate::accounts::direct::{AccountRef, DeviceAccount, DeviceAccounts};
use crate::family::contract::{FamilyMemberRights, FamilyProfileKind, FamilyRights, FamilyRole, FamilySwitches};
use crate::family::limits::{FAMILY_MAX_GUESTS, FAMILY_MAX_PROFILES};
use crate::family::rights::{FamilyRightsContext, can_manage_guest, family_rights_of};
use crate::family::rules::{capacity_error, same_user_id};

/// Une personne de la famille, telle que l'écran la montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyTile")]
pub struct FamilyTile {
    pub user_id: String,
    pub name: String,
    pub kind: FamilyProfileKind,
    pub image_tag: Option<String>,
    /// Un NOM de jeton de couleur.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub color: crate::wire::FixedStr,
    pub parent: bool,
    /// Les droits d'un membre ; rien pour les autres.
    pub rights: Option<FamilyMemberRights>,
    /// Qui a créé cet invité.
    pub created_by: Option<String>,
    /// L'appareil tient le jeton de ce profil : il s'ouvre ici.
    pub on_device: bool,
    /// Un code PIN protège ce profil (connu de l'appareil).
    pub has_pin: bool,
    /// Le profil ouvert en ce moment.
    pub current: bool,
    /// Le compte ouvert peut le retirer (et poser son PIN, pour un invité).
    pub manageable: bool,
    /// Les gestes de sa FICHE, dans l'ordre (`sheet`) ; aucun : elle ne s'ouvre pas.
    pub gestures: Vec<SheetGesture>,
}

/// Pourquoi on ne peut pas créer d'invité d'ici.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyGuestsBlock")]
pub enum GuestsBlock {
    /// Jellyfin ne laisse créer des comptes qu'à ses administrateurs.
    NotAdministrator,
    /// Le compte n'a pas le droit (membre sans le droit du propriétaire).
    NoRight,
    /// Six profils au plus.
    FamilyFull,
    /// Trois invités au plus.
    GuestsFull,
    /// Personne sur l'appareil ne peut écrire la famille (ni le propriétaire, ni un administrateur).
    ReadOnly,
}

/// Une famille que le compte ouvert peut rejoindre d'ici : son propriétaire est connecté sur l'appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyJoinOffer")]
pub struct JoinOffer {
    pub owner: AccountRef,
    pub owner_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilyView")]
pub struct FamilyView {
    /// La place du compte ouvert dans SA famille ; rien : il n'en a pas.
    pub role: Option<FamilyProfileKind>,
    pub source: Option<FamilySource>,
    pub owner_name: Option<String>,
    /// Propriétaire, membres, invités — l'ordre de la famille.
    pub profiles: Vec<FamilyTile>,
    pub rights: FamilyRights,
    /// Un compte de l'appareil peut écrire la famille (le propriétaire, ou un administrateur de Jellyfin).
    pub writable: bool,
    /// Créer un invité d'ici : rien = possible ; sinon pourquoi pas.
    pub guests_block: Option<GuestsBlock>,
    /// Ajouter un membre (se connecter sur cet appareil puis accepter) : faux quand la famille est pleine.
    pub can_add_member: bool,
    /// « Créer ma famille » : le compte n'est d'aucune famille.
    pub can_found: bool,
    pub joinable: Vec<JoinOffer>,
    pub max_profiles: i64,
    pub max_guests: i64,
}

/// Ce dont la vue a besoin.
pub(super) struct ViewInput<'a> {
    pub actor: &'a DeviceAccount,
    pub accounts: &'a DeviceAccounts,
    pub document: Option<&'a FamilyDocument>,
    pub source: Option<FamilySource>,
    pub writable: bool,
    /// Le compte garde un LIEN vers une famille que l'appareil n'a pas pu lui retirer (périmé,
    /// Jellyfin muet) : il ne fonde ni ne rejoint tant qu'il est là.
    pub linked: bool,
    /// Les familles du même serveur que l'appareil a vues (pour « Rejoindre »).
    pub nearby: Vec<&'a FamilyDocument>,
}

fn on_device<'a>(accounts: &'a DeviceAccounts, server_id: &str, user_id: &str) -> Option<&'a DeviceAccount> {
    accounts.accounts.iter().find(|account| {
        account.signed_in && same_user_id(&account.server_id, server_id) && same_user_id(&account.user_id, user_id)
    })
}

fn tiles(input: &ViewInput<'_>, document: &FamilyDocument, rights: &FamilyRights) -> Vec<FamilyTile> {
    document
        .people()
        .into_iter()
        .map(|(kind, person)| {
            let device = on_device(input.accounts, &document.server_id, &person.user_id);
            let member = document.member(&person.user_id);
            let guest = document.guest(&person.user_id);
            let actor = &input.actor.user_id;
            let manageable = match kind {
                FamilyProfileKind::Owner => false,
                FamilyProfileKind::Member => rights.manage_members,
                FamilyProfileKind::Guest => {
                    can_manage_guest(rights, guest.map(|guest| guest.created_by.as_str()), actor)
                }
            };
            let manageable = manageable && input.writable;
            let current = same_user_id(&person.user_id, actor);
            let has_pin = device.is_some_and(|account| account.pin.is_some());
            let parent = member.is_some_and(|member| member.parent);
            let gestures = sheet_gestures(&SheetInput {
                kind,
                manageable,
                current,
                has_pin,
                parent,
                create_guests: member.is_some_and(|member| member.rights.create_guests),
                manage_roles: rights.manage_roles == Some(true),
            });
            FamilyTile {
                user_id: person.user_id.clone(),
                name: person.name.clone(),
                kind,
                image_tag: device
                    .and_then(|account| account.image_tag.clone())
                    .or(person.image_tag.clone()),
                color: person.shown_color(),
                parent,
                rights: member.map(|member| member.rights),
                created_by: guest.map(|guest| guest.created_by.clone()),
                on_device: device.is_some(),
                has_pin,
                current,
                manageable,
                gestures,
            }
        })
        .collect()
}

fn guests_block(input: &ViewInput<'_>, document: &FamilyDocument, rights: &FamilyRights) -> Option<GuestsBlock> {
    if !input.writable {
        return Some(GuestsBlock::ReadOnly);
    }
    if !input.actor.is_administrator {
        return Some(GuestsBlock::NotAdministrator);
    }
    if !rights.create_guests {
        return Some(GuestsBlock::NoRight);
    }
    match capacity_error(FamilyProfileKind::Guest, &document.counts()) {
        Some("family.guests_full") => Some(GuestsBlock::GuestsFull),
        Some(_) => Some(GuestsBlock::FamilyFull),
        None => None,
    }
}

/// La vue de la famille du compte ouvert.
pub(super) fn family_view(input: &ViewInput<'_>) -> FamilyView {
    let actor = input.actor;
    let document = input
        .document
        .filter(|document| document.kind_of(&actor.user_id).is_some());
    let role = document.and_then(|document| document.kind_of(&actor.user_id));
    let member = document.and_then(|document| document.member(&actor.user_id));
    let family_role = match role {
        Some(FamilyProfileKind::Owner) => Some(FamilyRole::Owner),
        Some(FamilyProfileKind::Member) => Some(FamilyRole::Member),
        _ => None,
    };
    // Sans serveur, ni l'administration ni ses interrupteurs : la Famille et les invités existent toujours.
    let switches = FamilySwitches {
        families: true,
        guests: true,
        guest_requests: Some(false),
    };
    let context = FamilyRightsContext {
        parent: member.map(|member| member.parent),
        creation: None,
    };
    let rights = family_rights_of(family_role, member.map(|member| &member.rights), &switches, &context);
    let joinable = if role.is_none() && !input.linked {
        input
            .nearby
            .iter()
            .filter(|family| family.kind_of(&actor.user_id).is_none())
            .filter(|family| on_device(input.accounts, &family.server_id, &family.owner.user_id).is_some())
            .filter(|family| capacity_error(FamilyProfileKind::Member, &family.counts()).is_none())
            .map(|family| JoinOffer {
                owner: AccountRef {
                    server_id: family.server_id.clone(),
                    user_id: family.owner.user_id.clone(),
                },
                owner_name: family.owner.name.clone(),
            })
            .collect()
    } else {
        Vec::new()
    };
    FamilyView {
        role,
        source: document.and(input.source),
        owner_name: document.map(|document| document.owner.name.clone()),
        profiles: document
            .map(|document| tiles(input, document, &rights))
            .unwrap_or_default(),
        guests_block: document.and_then(|document| guests_block(input, document, &rights)),
        can_add_member: document.is_some_and(|document| {
            rights.manage_members
                && input.writable
                && capacity_error(FamilyProfileKind::Member, &document.counts()).is_none()
        }),
        can_found: role.is_none() && !input.linked,
        joinable,
        rights,
        writable: document.is_some() && input.writable,
        max_profiles: FAMILY_MAX_PROFILES,
        max_guests: FAMILY_MAX_GUESTS,
    }
}

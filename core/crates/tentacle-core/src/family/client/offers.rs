//! Ce que Réglages › Famille PROPOSE : l'entrée elle-même, inviter et ajouter
//! un invité, « Reproposer le code PIN et la photo », le rôle de parent, la
//! couleur du visage. Pendants de `familyGestures.ts`, `familyPromptsOffer.ts`,
//! `familyRolesClient.ts` et `familyFaceColor.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::actions::{family_actions, is_own_profile, session_manages, viewer_of};
use super::types::{FamilyOverview, FamilyProfile, IncomingInvitation};
use crate::family::contract::{FamilyProfileKind, FamilyRole};
use crate::family::iso_date::js_date_parse;
use crate::family::picker::PickerListing;
use crate::family::rights::{PromptsResetTarget, can_reset_prompts};
use crate::family::roles::is_parental_none;
use crate::family::rules::same_user_id;

/// Les refus qui disent « ce geste n'existe pas pour ce compte » — il ne se
/// montre pas, même grisé. Les autres (famille pleine) le montrent, expliqué.
const ABSENT: [&str; 9] = [
    "family.disabled",
    "family.guests_disabled",
    "family.create_family_denied",
    "family.create_guests_denied",
    "family.guest_right_required",
    "family.not_owner",
    "family.guest_account",
    "family.review_account",
    "family.personal_session_required",
];

pub fn family_gesture_exists(refusal: Option<&str>) -> bool {
    refusal.is_none_or(|code| !ABSENT.contains(&code))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyGrowth {
    pub invite: bool,
    pub add_guest: bool,
}

/// Inviter et ajouter un invité existent-ils pour cette session ?
pub fn family_growth(overview: &FamilyOverview) -> FamilyGrowth {
    if !session_manages(&overview.account) {
        return FamilyGrowth::default();
    }
    let actions = family_actions(overview);
    let member = overview
        .family
        .as_ref()
        .is_some_and(|family| family.role == FamilyRole::Member);
    FamilyGrowth {
        invite: !member && family_gesture_exists(actions.invite),
        add_guest: family_gesture_exists(actions.add_guest),
    }
}

/// Les invitations auxquelles on peut répondre : aucune si l'administration a coupé la Famille.
pub fn answerable_invitations(overview: &FamilyOverview) -> &[IncomingInvitation] {
    if overview.switches.families {
        &overview.incoming
    } else {
        &[]
    }
}

/// L'entrée « Famille » se montre-t-elle ? Une famille, une invitation encore
/// valable, ou un geste possible. Sans vue d'ensemble (serveur sans Famille) : non.
pub fn family_entry_shown(overview: Option<&FamilyOverview>, now: i64) -> bool {
    let Some(overview) = overview else {
        return false;
    };
    if overview.family.is_some() {
        return true;
    }
    let pending = |invitation: &IncomingInvitation| js_date_parse(&invitation.expires_at).is_some_and(|at| at > now);
    if answerable_invitations(overview).iter().any(pending) {
        return true;
    }
    let growth = family_growth(overview);
    growth.invite || growth.add_guest
}

/// « Reproposer le code PIN et la photo » : `pinAndPhoto`, `photo`, ou rien.
pub fn prompts_reset_offer(
    overview: &FamilyOverview,
    profile: &FamilyProfile,
    viewer_user_id: Option<&str>,
) -> Option<&'static str> {
    let (family, viewer) = (overview.family.as_ref()?, viewer_of(viewer_user_id)?);
    if !session_manages(&overview.account) {
        return None;
    }
    let target = PromptsResetTarget {
        user_id: profile.user_id.clone(),
        kind: profile.kind,
        parent: Some(profile.parent == Some(true)),
        created_by: Some(
            profile
                .created_by
                .clone()
                .unwrap_or_else(|| family.owner.user_id.clone()),
        ),
    };
    if !can_reset_prompts(&family.rights, &target, viewer) {
        return None;
    }
    let no_photo = profile.image_tag.is_none();
    if profile.kind == FamilyProfileKind::Guest {
        return no_photo.then_some("photo");
    }
    (no_photo || profile.has_pin != Some(true)).then_some("pinAndPhoto")
}

/// Ce profil a-t-il un contrôle parental qui restreint quelque chose ?
pub fn has_parental_control(profile: &FamilyProfile) -> bool {
    profile
        .parental
        .as_ref()
        .and_then(Option::as_ref)
        .is_some_and(|controls| !is_parental_none(controls))
}

pub fn is_family_parent(profile: &FamilyProfile) -> bool {
    profile.kind == FamilyProfileKind::Member && profile.parent == Some(true)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileRoleActions {
    /// Nommer ce membre parent, ou le lui retirer.
    pub role: bool,
    /// Il a un contrôle parental : le retirer d'abord.
    pub role_blocked_by_parental: bool,
    /// Régler le contrôle parental de ce membre mineur.
    pub member_parental: bool,
}

pub fn profile_role_actions(
    overview: &FamilyOverview,
    profile: &FamilyProfile,
    viewer_user_id: Option<&str>,
) -> ProfileRoleActions {
    let (Some(family), Some(viewer)) = (overview.family.as_ref(), viewer_of(viewer_user_id)) else {
        return ProfileRoleActions::default();
    };
    if !session_manages(&overview.account)
        || profile.kind != FamilyProfileKind::Member
        || is_own_profile(profile, Some(viewer))
    {
        return ProfileRoleActions::default();
    }
    let role = family.rights.manage_roles == Some(true);
    ProfileRoleActions {
        role,
        role_blocked_by_parental: role && has_parental_control(profile) && !is_family_parent(profile),
        member_parental: family.rights.manage_minors == Some(true)
            && !is_family_parent(profile)
            && profile.parental.is_some(),
    }
}

/// La couleur du profil du compte dans « Qui regarde ? » (dès deux profils).
pub fn personal_color_of(listing: Option<&PickerListing>) -> Option<&str> {
    let listing = listing.filter(|listing| listing.picker_required == Some(true))?;
    listing
        .profiles
        .iter()
        .find(|profile| profile.personal == Some(true))?
        .color
        .as_deref()
}

/// La couleur du compte dans sa famille (dès deux profils).
pub fn overview_color_of<'a>(overview: Option<&'a FamilyOverview>, account_id: Option<&str>) -> Option<&'a str> {
    let profiles = overview?.family.as_ref()?.profiles.as_slice();
    let account = viewer_of(account_id).filter(|_| profiles.len() >= 2)?;
    profiles
        .iter()
        .find(|profile| same_user_id(&profile.user_id, account))?
        .color
        .as_deref()
}

/// La couleur du visage : celle du profil actif, sinon celle du compte dans
/// « Qui regarde ? », sinon dans sa famille.
pub fn face_color_of<'a>(
    active_color: Option<&'a str>,
    listing: Option<&'a PickerListing>,
    overview: Option<&'a FamilyOverview>,
    account_id: Option<&str>,
) -> Option<&'a str> {
    viewer_of(active_color)
        .or_else(|| personal_color_of(listing))
        .or_else(|| overview_color_of(overview, account_id))
}

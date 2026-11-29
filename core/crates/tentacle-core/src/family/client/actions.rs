//! La Famille côté CLIENTS : ce que l'écran OFFRE d'après la vue d'ensemble
//! du serveur. Pendant de `familyClient.ts`. Rien n'y est décidé à la place
//! du serveur : ces règles servent à ne pas proposer un geste voué au refus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::{FamilyAccount, FamilyOverview, FamilyProfile};
use crate::family::contract::{FamilyProfileKind, FamilyRole};
use crate::family::rights::can_manage_guest;
use crate::family::rules::{FamilyCounts, capacity_error, capacity_error_within, same_user_id};

/// Cette session peut-elle GÉRER la famille (session personnelle, ou profil
/// qui gère derrière son code) ?
pub fn session_manages(account: &FamilyAccount) -> bool {
    account.personal_session || account.managing == Some(true)
}

/// Les places prises dans la famille : le propriétaire, les membres, les
/// invités, et les invitations en attente (elles réservent leur place).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnedCounts {
    pub profiles: usize,
    pub guests: usize,
    pub members: usize,
    pub pending: usize,
}

fn counts_of(profiles: &[FamilyProfile], pending: usize) -> OwnedCounts {
    let members = profiles
        .iter()
        .filter(|profile| profile.kind == FamilyProfileKind::Member)
        .count();
    let guests = profiles
        .iter()
        .filter(|profile| profile.kind == FamilyProfileKind::Guest)
        .count();
    OwnedCounts {
        profiles: 1 + members + guests + pending,
        guests,
        members,
        pending,
    }
}

pub fn family_counts(overview: &FamilyOverview) -> OwnedCounts {
    overview.family.as_ref().map_or_else(
        || counts_of(&[], 0),
        |family| counts_of(&family.profiles, family.pending_invitations.len()),
    )
}

/// @deprecated v1 — les places de `owned`.
pub fn owned_counts(overview: &FamilyOverview) -> OwnedCounts {
    overview.owned.as_ref().map_or_else(
        || counts_of(&[], 0),
        |owned| counts_of(&owned.profiles, owned.pending_invitations.len()),
    )
}

fn tally(counts: OwnedCounts) -> FamilyCounts {
    let whole = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    FamilyCounts {
        members: whole(counts.members),
        guests: whole(counts.guests),
        pending_invitations: whole(counts.pending),
    }
}

/// Inviter, ajouter un invité : le refus attendu, ou rien (le geste se propose).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OwnerActions {
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub invite: Option<crate::wire::FixedStr>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub add_guest: Option<crate::wire::FixedStr>,
}

pub fn family_actions(overview: &FamilyOverview) -> OwnerActions {
    let FamilyOverview {
        account,
        switches,
        family,
        ..
    } = overview;
    let base = if account.review_account {
        Some("family.review_account")
    } else if family.is_none() && account.can_own != Some(true) {
        Some("family.guest_account")
    } else if !switches.families {
        Some("family.disabled")
    } else {
        None
    };
    let tally = tally(family_counts(overview));
    // La limite EN VIGUEUR que dit le serveur (1.51.0 : réglée par l'administration).
    let max = overview.max_profiles();
    let creation = account.creation;
    let denied = |pick: fn(&crate::family::contract::FamilyCreationAllowed) -> bool| {
        creation.is_some_and(|allowed| !pick(&allowed))
    };
    let founding =
        (family.is_none() && denied(|allowed| allowed.create_family)).then_some("family.create_family_denied");
    let member = family.as_ref().is_some_and(|family| family.role == FamilyRole::Member);
    let invite = base.or_else(|| {
        if member {
            Some("family.not_owner")
        } else {
            founding.or_else(|| capacity_error_within(FamilyProfileKind::Member, &tally, max))
        }
    });
    let add_guest = base.or_else(|| {
        if !switches.guests {
            Some("family.guests_disabled")
        } else if denied(|allowed| allowed.create_guests) {
            Some("family.create_guests_denied")
        } else {
            founding.or_else(|| {
                let needs_right = family
                    .as_ref()
                    .is_some_and(|family| family.role == FamilyRole::Member && !family.rights.create_guests);
                if needs_right {
                    Some("family.guest_right_required")
                } else {
                    capacity_error_within(FamilyProfileKind::Guest, &tally, max)
                }
            })
        }
    });
    OwnerActions { invite, add_guest }
}

/// @deprecated v1 — les gestes du propriétaire d'après `owned`.
pub fn owner_actions(overview: &FamilyOverview) -> OwnerActions {
    let FamilyOverview { account, switches, .. } = overview;
    let base = if !account.personal_session {
        Some("family.personal_session_required")
    } else if account.review_account {
        Some("family.review_account")
    } else if account.can_own != Some(true) {
        Some("family.guest_account")
    } else if !switches.families {
        Some("family.disabled")
    } else {
        None
    };
    let tally = tally(owned_counts(overview));
    OwnerActions {
        invite: base.or_else(|| capacity_error(FamilyProfileKind::Member, &tally)),
        add_guest: base.or_else(|| {
            if switches.guests {
                capacity_error(FamilyProfileKind::Guest, &tally)
            } else {
                Some("family.guests_disabled")
            }
        }),
    }
}

/// Le rôle de celui qui regarde : `owner`, `member`, ou `none`.
pub fn family_viewer_role(overview: &FamilyOverview) -> &'static str {
    match overview.family.as_ref().map(|family| family.role) {
        Some(FamilyRole::Owner) => "owner",
        Some(FamilyRole::Member) => "member",
        None => "none",
    }
}

pub fn family_owner_name(overview: &FamilyOverview) -> Option<&str> {
    overview.family.as_ref().map(|family| family.owner.name.as_str())
}

/// Un identifiant vide vaut « personne ».
pub(super) fn viewer_of(viewer_user_id: Option<&str>) -> Option<&str> {
    viewer_user_id.filter(|viewer| !viewer.is_empty())
}

pub fn is_own_profile(profile: &FamilyProfile, viewer_user_id: Option<&str>) -> bool {
    viewer_of(viewer_user_id).is_some_and(|viewer| same_user_id(&profile.user_id, viewer))
}

/// Ce que l'on peut faire d'un profil de la famille.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileActions {
    pub pin: bool,
    pub remove: bool,
    /// `createGuests` (un membre) ou `requestTitles` (un invité) ; rien : aucun droit à régler.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub right: Option<crate::wire::FixedStr>,
}

/// « Peut demander » est-il réglable ici ? L'extension qui sait demander
/// (`guest_requests`), la Famille et les invités allumés, et le droit du compte.
pub fn may_grant_guest_requests(overview: &FamilyOverview, guest_requests: Option<bool>) -> bool {
    let switches = overview.switches;
    if guest_requests != Some(true) || !switches.families || !switches.guests {
        return false;
    }
    overview
        .account
        .creation
        .and_then(|allowed| allowed.grant_guest_requests)
        != Some(false)
}

pub fn profile_actions(
    overview: &FamilyOverview,
    profile: &FamilyProfile,
    viewer_user_id: Option<&str>,
    guest_requests: Option<bool>,
) -> ProfileActions {
    let (Some(family), Some(viewer)) = (overview.family.as_ref(), viewer_of(viewer_user_id)) else {
        return ProfileActions::default();
    };
    if !session_manages(&overview.account)
        || profile.kind == FamilyProfileKind::Owner
        || is_own_profile(profile, Some(viewer))
    {
        return ProfileActions::default();
    }
    if profile.kind == FamilyProfileKind::Member {
        let owner = family.rights.manage_members;
        // Profils invités coupés par l'administration : « peut créer des invités » n'existe pas.
        return ProfileActions {
            pin: false,
            remove: owner,
            right: (owner && overview.switches.guests).then_some("createGuests"),
        };
    }
    let manage = can_manage_guest(&family.rights, profile.created_by.as_deref(), viewer);
    let regulates = family.rights.manage_members || family.rights.manage_minors == Some(true);
    ProfileActions {
        pin: manage,
        remove: manage,
        right: (regulates && may_grant_guest_requests(overview, guest_requests)).then_some("requestTitles"),
    }
}

pub fn guest_can_request(profile: &FamilyProfile) -> bool {
    profile.guest_rights.is_some_and(|rights| rights.request_titles)
}

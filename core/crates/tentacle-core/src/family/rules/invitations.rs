//! Les invitations : leur état réel, et les gardes anti-abus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::family::limits::{
    DAY_MS, FAMILY_DECLINE_COOLDOWN_MS, FAMILY_GUESTS_PER_DAY, FAMILY_INVITES_PER_DAY, FAMILY_MAX_PENDING_PER_INVITEE,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FamilyInvitationStatus {
    Pending,
    Accepted,
    Declined,
    Cancelled,
    Expired,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InvitationState {
    pub status: FamilyInvitationStatus,
    #[ts(type = "number")]
    pub expires_at: i64,
}

/// L'état réel d'une invitation : en attente au-delà de sa date, elle a expiré.
pub fn effective_invitation_status(invitation: &InvitationState, now: i64) -> FamilyInvitationStatus {
    if invitation.status == FamilyInvitationStatus::Pending && invitation.expires_at <= now {
        FamilyInvitationStatus::Expired
    } else {
        invitation.status
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InviteHistory {
    /// Une invitation de cette famille attend déjà ce compte.
    pub pending_for_invitee: bool,
    /// Dernier refus de ce compte à ce propriétaire (ms), ou rien.
    #[ts(type = "number | null")]
    pub last_declined_at: Option<i64>,
    /// Dates (ms) des invitations envoyées par ce propriétaire sur les dernières 24 h.
    #[ts(type = "Array<number>")]
    pub sent_in_last_day: Vec<i64>,
    /// Invitations en attente pour ce compte, toutes familles confondues.
    #[ts(type = "number")]
    pub invitee_pending_total: i64,
}

/// Un refus anti-abus : son code, et quand réessayer (ms) s'il y a lieu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InviteBlock {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub code: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub retry_at: Option<i64>,
}

/// Les dates des dernières 24 heures, de la plus ancienne à la plus récente.
fn recent_sorted(dates: &[i64], now: i64) -> Vec<i64> {
    let mut recent: Vec<i64> = dates.iter().copied().filter(|at| now - at < DAY_MS).collect();
    recent.sort_unstable();
    recent
}

/// Les gardes anti-abus d'une invitation, dans l'ordre où elles se disent.
pub fn invite_block(history: &InviteHistory, now: i64) -> Option<InviteBlock> {
    if history.pending_for_invitee {
        return Some(InviteBlock {
            code: "family.invite_pending",
            retry_at: None,
        });
    }
    if let Some(declined_at) = history
        .last_declined_at
        .filter(|at| now - at < FAMILY_DECLINE_COOLDOWN_MS)
    {
        return Some(InviteBlock {
            code: "family.invite_cooldown",
            retry_at: Some(declined_at + FAMILY_DECLINE_COOLDOWN_MS),
        });
    }
    let recent = recent_sorted(&history.sent_in_last_day, now);
    if recent.len() >= FAMILY_INVITES_PER_DAY {
        return Some(InviteBlock {
            code: "family.invite_quota",
            retry_at: Some(recent[0] + DAY_MS),
        });
    }
    if history.invitee_pending_total >= FAMILY_MAX_PENDING_PER_INVITEE {
        return Some(InviteBlock {
            code: "family.invite_quota",
            retry_at: None,
        });
    }
    None
}

/// Créer un invité, c'est créer un compte Jellyfin : pas plus de
/// `FAMILY_GUESTS_PER_DAY` sur 24 heures glissantes.
pub fn guest_quota_block(created_in_last_day: &[i64], now: i64) -> Option<InviteBlock> {
    let recent = recent_sorted(created_in_last_day, now);
    if recent.len() < FAMILY_GUESTS_PER_DAY {
        return None;
    }
    Some(InviteBlock {
        code: "family.guest_quota",
        retry_at: Some(recent[0] + DAY_MS),
    })
}

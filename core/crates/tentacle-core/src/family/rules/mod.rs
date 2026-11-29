//! La Famille — les règles PURES de `familyRules.ts` : appliquées par le
//! serveur, lisibles par les clients (aucune n'y est jamais décidée à la place
//! du serveur). Ni horloge ni base : `now` entre en argument.
//!
//! Non portée : `selectCandidates`, dépréciée depuis la v2 — sa remplaçante
//! `familyCandidates` est dans `family::candidates`.

mod capacity;
mod identity;
mod invitations;
mod names;
mod pin;

pub use capacity::{
    FamilyCounts, can_accept_invitation, capacity_error, capacity_error_within, is_picker_required,
    is_profile_kind_allowed,
};
pub use identity::{default_profile_color, fold_user_id, is_profile_color, same_user_id};
pub use invitations::{
    FamilyInvitationStatus, InvitationState, InviteBlock, InviteHistory, effective_invitation_status,
    guest_quota_block, invite_block,
};
pub use names::{guest_account_name, normalize_guest_name};
pub use pin::{
    PinAttemptState, PinFailureOutcome, PinGate, after_pin_failure, is_valid_pin, is_valid_pin_text, pin_gate,
    pin_lock_duration,
};

#[cfg(test)]
mod tests;

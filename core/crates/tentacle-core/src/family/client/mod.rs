//! La Famille côté CLIENTS — ce que les écrans OFFRENT d'après la vue
//! d'ensemble du serveur (`GET /api/family`). Rien n'y est décidé à la place
//! du serveur, qui revérifie chaque geste.

mod actions;
mod door;
mod invitations;
mod offers;
mod summary;
#[cfg(test)]
mod tests;
mod types;

pub use actions::{
    OwnedCounts, OwnerActions, ProfileActions, family_actions, family_counts, family_owner_name, family_viewer_role,
    guest_can_request, is_own_profile, may_grant_guest_requests, owned_counts, owner_actions, profile_actions,
    session_manages,
};
pub(crate) use door::reading;
pub use door::{FamilyClientAnswer, FamilyClientIntent, FamilyReading, ProfileReading, handle_client};
pub use invitations::{
    CandidateView, candidate_view, family_poster_request_of, pick_poster_invitation, profile_color_stops,
};
pub use offers::{
    FamilyGrowth, ProfileRoleActions, answerable_invitations, face_color_of, family_entry_shown, family_gesture_exists,
    family_growth, has_parental_control, is_family_parent, overview_color_of, personal_color_of, profile_role_actions,
    prompts_reset_offer,
};
pub use summary::{
    FamilyFeature, FamilyLibraries, FamilyRightsSummary, FamilySimpleEditing, RightsSummaryLine, edited_summary_kinds,
    effective_max_rating, family_rights_summary, family_simple_editing,
};
pub use types::{
    FamilyAccount, FamilyOverview, FamilyOwnerRef, FamilyProfile, FamilyView, IncomingInvitation, OwnedFamily,
};

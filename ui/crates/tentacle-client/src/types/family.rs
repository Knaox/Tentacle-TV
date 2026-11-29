//! Domaine `family` : la Famille, « Qui regarde ? », le PIN.

pub use tentacle_core::family::{FamilyAnswer, FamilyEvent, FamilyIntent};
// ── comptes : la Famille sans serveur, « Qui regarde ? », le pavé, la Famille du serveur.
pub use tentacle_core::family::contract::{FamilyMemberRights, FamilyProfileKind};
pub use tentacle_core::family::direct::sheet::SheetGesture as DirectFamilyGesture;
pub use tentacle_core::family::direct::{
    DirectFamilyAnswer, DirectFamilyIntent, FamilySource as DirectFamilySource, FamilyTile as DirectFamilyTile,
    FamilyView as DirectFamilyView, GuestsBlock as DirectFamilyGuestsBlock, JoinOffer as DirectFamilyJoinOffer,
};
pub use tentacle_core::family::pin_entry::{PinEntry, PinPhase, PinPress};
pub use tentacle_core::family::profile_refusal::ProfileRefusal;
pub use tentacle_core::family::{
    FamilyRulesAnswer, FamilyRulesIntent, FamilyServerAnswer, FamilyServerIntent, ServerFamily,
};
// ── comptes : ce que Réglages › Famille offre avec un serveur (gestes permis, par profil).
pub use tentacle_core::family::client::{
    CandidateView, IncomingInvitation, candidate_view, pick_poster_invitation, profile_color_stops,
};
pub use tentacle_core::family::client::{FamilyReading as ServerFamilyReading, ProfileReading as ServerProfileReading};
// ── comptes : « Qui regarde ? » avec un serveur (la famille du compte, le choix et sa bascule).
pub use tentacle_core::family::picker::PickerStay;
pub use tentacle_core::family::picker_door::{PickOutcome, PickerLaunchSetting, PickerProfilesView, PickerTile};
pub use tentacle_core::family::{FamilySessionAnswer, FamilySessionIntent};
// ── comptes : le contrôle parental d'un invité ou d'un membre mineur, à l'écran.
pub use tentacle_core::family::parental::{
    AccessScheduleDto, GuestParentalCeiling, GuestParentalControls, guest_parental_none,
};
pub use tentacle_core::family::parental_age::ParentalRating;
pub use tentacle_core::family::parental_model;
